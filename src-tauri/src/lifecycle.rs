//! Window close and application quit.
//!
//! Everything that decides what clicking X, Quit in the tray, or a log-out actually does. It started
//! in `recovery.rs` as the guard that protected an unsaved transcript (issue #25); with a
//! tray in the picture (issue #22) closing can also mean *keep running*, and that decision
//! belongs next to the rest of it rather than inside the recovery spool.
//!
//! The invariant that matters: a live caption session is never ended, and unsaved captions
//! are never dropped, as a side effect of a window closing — while the window itself can
//! always still be closed, even if the front-end has stopped answering.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use tauri::{AppHandle, Manager, State};

use crate::errors::{AppError, id};
use crate::overlay::OVERLAY_LABEL;
use crate::session::SessionManager;

/// Label of the window the operator drives. The overlay is a caption surface with no
/// controls, so it is never the window an answer is wanted from.
pub const OPERATOR_LABEL: &str = "operator";

/// How long an exit waits for a session still running to give back its devices.
const EXIT_STOP_TIMEOUT: Duration = Duration::from_secs(2);

/// What a close request — the window's X, Alt+F4, Task View's X — does to a window.
#[derive(Debug, PartialEq, Eq)]
pub enum OnClose {
    /// Let the window close.
    Close,
    /// Hold it and ask the front-end, which may be holding something the operator would lose.
    Ask,
    /// Hide it instead of closing it.
    Hide,
}

/// What macOS is told when it asks the application to end: Quit in the Dock or from another
/// application, a log-out, a restart, a shutdown.
#[derive(Debug, PartialEq, Eq)]
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub enum OnTerminate {
    /// End now: nothing would be lost, or the operator has already answered.
    End,
    /// Refuse, and run the app's own quit, which stops the session and asks first.
    Ask,
}

/// How long an intercepted close waits for the front-end to say it is on it. Generous next to
/// an event-loop round trip and short next to a person noticing a window that did not close.
pub const ACK_TIMEOUT: Duration = Duration::from_secs(3);

/// What a close should do, and whether one is currently being answered.
///
/// The front-end keeps `guard` and `close_to_tray` current. Two rules stop this from ever
/// producing a window that will not close: while both are false the close event is not
/// touched at all, and an interception the front-end does not acknowledge within
/// `ACK_TIMEOUT` is released — so a renderer that wedges while something was unsaved costs
/// the operator three seconds, not Task Manager.
#[derive(Default)]
pub struct CloseGuard {
    /// Something would be lost by quitting now: unsaved captions, or a live session.
    guard: AtomicBool,
    /// The operator asked for closing the window to leave the app running in the tray.
    close_to_tray: AtomicBool,
    confirmed: AtomicBool,
    /// Closes intercepted so far, and how many of them the front-end answered for. Counters
    /// rather than a flag so a second close attempt cannot be satisfied by the first ack.
    attempts: AtomicU64,
    acked: AtomicU64,
}

impl CloseGuard {
    pub fn set(&self, guard: bool) {
        self.guard.store(guard, Ordering::Relaxed);
    }

    pub fn set_close_to_tray(&self, enabled: bool) {
        self.close_to_tray.store(enabled, Ordering::Relaxed);
    }

    /// True while a close should be intercepted rather than allowed to destroy the window.
    /// Once the operator has answered, this stays false so the quit goes straight through.
    pub fn should_intercept(&self) -> bool {
        !self.confirmed.load(Ordering::Relaxed)
            && (self.guard.load(Ordering::Relaxed) || self.close_to_tray.load(Ordering::Relaxed))
    }

    /// What a close request on the window labelled `label` should do.
    ///
    /// The overlay is hidden, always. It is created once, from `tauri.conf.json`, and nothing
    /// creates it again: closed, it left Show overlay doing nothing and placing it failing
    /// until a restart that ends the session. Yet in move mode it takes focus, and tao keeps
    /// the system menu on an undecorated window, so Alt+F4 and Task View's X reach it. Quitting
    /// never asks it: `app.exit` ends the event loop without a close request to any window,
    /// and the operator window's `Destroyed` is what calls it.
    pub fn on_close_requested(&self, label: &str) -> OnClose {
        match label {
            OVERLAY_LABEL => OnClose::Hide,
            OPERATOR_LABEL if self.should_intercept() => OnClose::Ask,
            _ => OnClose::Close,
        }
    }

    /// What to answer when the system asks the application to end. Keeping the app in the tray
    /// is what closing the window means, never a reason to refuse a log-out.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub fn on_terminate_requested(&self) -> OnTerminate {
        if self.guard.load(Ordering::Relaxed) && !self.confirmed.load(Ordering::Relaxed) {
            OnTerminate::Ask
        } else {
            OnTerminate::End
        }
    }

    /// Record an interception and return its number, for the watchdog to check against.
    pub fn begin_attempt(&self) -> u64 {
        self.attempts.fetch_add(1, Ordering::Relaxed) + 1
    }

    /// Whether the front-end took responsibility for attempt `attempt`.
    pub fn acknowledged(&self, attempt: u64) -> bool {
        self.acked.load(Ordering::Relaxed) >= attempt
    }

    fn ack(&self) {
        self.acked
            .store(self.attempts.load(Ordering::Relaxed), Ordering::Relaxed);
    }

    fn confirm(&self) {
        self.confirmed.store(true, Ordering::Relaxed);
    }

    /// Give up on an unanswered interception: the operator asked to close and nothing is
    /// listening, so holding the window shut protects nobody.
    pub fn release(&self) {
        self.confirm();
    }
}

/// Bring the operator window back and put it in front — from the tray, from a second launch,
/// or from the front-end itself when it is about to ask a question and cannot assume the
/// window is on screen.
pub fn show_operator_window(app: &AppHandle) {
    let Some(window) = app.get_webview_window(OPERATOR_LABEL) else {
        return;
    };
    let _ = window.show();
    let _ = window.unminimize();
    let _ = window.set_focus();
}

#[cfg(target_os = "macos")]
pub use macos_impl::guard_termination;

#[cfg(target_os = "macos")]
mod macos_impl {
    use std::sync::OnceLock;

    use objc2::runtime::{AnyObject, Imp, Sel};
    use objc2::{MainThreadMarker, sel};
    use objc2_app_kit::{NSApplication, NSApplicationTerminateReply};
    use tauri::{AppHandle, Manager};

    use super::{CloseGuard, OnTerminate, show_operator_window};

    /// The app, for a callback AppKit gives nothing of ours to.
    static APP: OnceLock<AppHandle> = OnceLock::new();

    /// Have macOS ask before it ends the application. Main thread, from `setup`.
    ///
    /// Quit in the Dock, a log-out and a restart do not go through the application menu: AppKit
    /// asks its delegate `applicationShouldTerminate:` and, tao's having no such method, ended
    /// the process at once with an unsaved transcript still in the window. The method is added
    /// to tao's delegate class, which AppKit then finds like any other.
    pub fn guard_termination(app: &AppHandle) {
        let Some(main) = MainThreadMarker::new() else {
            tracing::warn!("quitting from the Dock is not guarded: not on the main thread");
            return;
        };
        let Some(delegate) = NSApplication::sharedApplication(main).delegate() else {
            tracing::warn!("quitting from the Dock is not guarded: no application delegate");
            return;
        };
        let _ = APP.set(app.clone());
        let delegate: &AnyObject = delegate.as_ref();
        let class = std::ptr::from_ref(delegate.class()).cast_mut();
        // SAFETY: `should_terminate` has the signature AppKit calls this method with (`self`,
        // the selector and the sender in, an `NSUInteger` out), which the encoding states;
        // `Imp` is only the type the runtime stores every implementation under.
        let added = unsafe {
            let implementation = std::mem::transmute::<
                extern "C-unwind" fn(
                    *mut AnyObject,
                    Sel,
                    *mut AnyObject,
                ) -> NSApplicationTerminateReply,
                Imp,
            >(should_terminate);
            objc2::ffi::class_addMethod(
                class,
                sel!(applicationShouldTerminate:),
                implementation,
                c"Q@:@".as_ptr(),
            )
        };
        if !added.as_bool() {
            tracing::warn!("quitting from the Dock is not guarded: the delegate already answers");
        }
    }

    /// `applicationShouldTerminate:`. Refused rather than deferred (`NSTerminateLater`), which
    /// holds the run loop in a mode of its own until answered, with the question to ask on a
    /// page that needs that run loop. macOS then says that the app interrupted the log-out; once
    /// the question is answered the app quits, and the log-out can be asked for again. A window
    /// that does not answer is given up on after `ACK_TIMEOUT`, by `tray::request_quit`.
    extern "C-unwind" fn should_terminate(
        _delegate: *mut AnyObject,
        _selector: Sel,
        _sender: *mut AnyObject,
    ) -> NSApplicationTerminateReply {
        let Some(app) = APP.get() else {
            return NSApplicationTerminateReply::TerminateNow;
        };
        match app.state::<CloseGuard>().on_terminate_requested() {
            OnTerminate::End => NSApplicationTerminateReply::TerminateNow,
            OnTerminate::Ask => {
                // Off this callback, so AppKit has its answer before any window is touched.
                let app = app.clone();
                tauri::async_runtime::spawn(async move {
                    show_operator_window(&app);
                    crate::tray::request_quit(&app);
                });
                NSApplicationTerminateReply::TerminateCancel
            }
        }
    }
}

/// What the process does with an application event outside any window. On macOS a click on the
/// Dock icon, or opening the app again from Finder, brings back an operator window that was
/// hidden to the menu bar.
pub fn on_run_event(app: &AppHandle, event: &tauri::RunEvent) {
    match event {
        tauri::RunEvent::Exit => release_everything(app),
        #[cfg(target_os = "macos")]
        tauri::RunEvent::Reopen { .. } => show_operator_window(app),
        _ => {}
    }
}

/// Give back what outlives the windows or holds a device, whichever way the app ends: every one
/// of them, `app.exit` included, comes through `RunEvent::Exit`.
fn release_everything(app: &AppHandle) {
    crate::hotkeys::release(app);
    let manager = app.state::<SessionManager>();
    manager.discard_local_pending();
    if manager.is_active() {
        let _ = tauri::async_runtime::block_on(tokio::time::timeout(
            EXIT_STOP_TIMEOUT,
            manager.stop(app),
        ));
    }
    app.state::<crate::whisper::ModelCache>().clear();
    crate::whisper::end_all_helpers();
    crate::awake::release();
    app.state::<crate::clipboard::ClipboardState>().release();
}

/// Sent the moment the front-end receives a close or quit request, before it starts stopping
/// the session. It only claims "something is handling this"; the answer follows separately.
#[tauri::command]
pub async fn ack_close(close_guard: State<'_, CloseGuard>) -> Result<(), AppError> {
    close_guard.ack();
    Ok(())
}

#[tauri::command]
pub async fn set_close_guard(
    close_guard: State<'_, CloseGuard>,
    guard: bool,
) -> Result<(), AppError> {
    close_guard.set(guard);
    Ok(())
}

/// Mirror the operator's "keep running in the tray" preference into the core, so the close
/// event knows to hold the window open for a hide rather than let it be destroyed.
#[tauri::command]
pub async fn set_close_to_tray(
    close_guard: State<'_, CloseGuard>,
    enabled: bool,
) -> Result<(), AppError> {
    close_guard.set_close_to_tray(enabled);
    Ok(())
}

/// Put the operator window away without ending anything. The session, the overlay and the
/// transcript all carry on; the tray is how they come back.
#[tauri::command]
pub async fn hide_to_tray(app: AppHandle) -> Result<(), AppError> {
    if let Some(window) = app.get_webview_window(OPERATOR_LABEL) {
        window
            .hide()
            .map_err(|error| AppError::with(id::OPERATOR_WINDOW, error))?;
    }
    Ok(())
}

#[tauri::command]
pub async fn show_operator(app: AppHandle) -> Result<(), AppError> {
    show_operator_window(&app);
    Ok(())
}

/// The operator answered and chose to leave.
///
/// Stopping the session again is intentional belt-and-braces: the front-end already awaited
/// a stop before it asked, so this is normally an immediate no-op, but it means the guarantee
/// that quitting releases the capture devices does not depend on the renderer having got
/// that far.
///
/// Local Whisper's Stop is different: it drains every second of audio still waiting, which
/// after a long backlog can take minutes, and the front-end stops waiting for it after a few
/// seconds. Whatever is still pending by now is discarded first — the quit prompt has already
/// said so — or this stop would queue behind that drain and the app would not close.
#[tauri::command]
pub async fn confirm_close(
    app: AppHandle,
    manager: State<'_, SessionManager>,
    close_guard: State<'_, CloseGuard>,
) -> Result<(), AppError> {
    close_guard.confirm();
    manager.discard_local_pending();
    manager.stop(&app).await;
    // The rest is given back by `release_everything`, on the way out.
    app.exit(0);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaves_a_close_alone_when_there_is_nothing_to_lose() {
        assert!(!CloseGuard::default().should_intercept());
    }

    #[test]
    fn intercepts_while_the_front_end_reports_something_to_lose() {
        let guard = CloseGuard::default();
        guard.set(true);
        assert!(guard.should_intercept());

        guard.set(false);
        assert!(!guard.should_intercept());
    }

    /// With the tray preference on, closing means *keep running* — so the event has to be
    /// held even when quitting would cost nothing.
    #[test]
    fn intercepts_a_close_that_is_meant_to_hide_to_the_tray() {
        let guard = CloseGuard::default();
        guard.set_close_to_tray(true);
        assert!(guard.should_intercept());

        guard.set_close_to_tray(false);
        assert!(!guard.should_intercept());
    }

    #[test]
    fn lets_the_quit_through_once_the_operator_has_answered() {
        let guard = CloseGuard::default();
        guard.set(true);
        guard.set_close_to_tray(true);
        guard.confirm();
        assert!(!guard.should_intercept());
    }

    /// Quit in the Dock and a log-out are refused only while something would be lost, and never
    /// again once the operator has answered or the watchdog has given up on the window.
    #[test]
    fn the_system_may_end_the_app_unless_something_would_be_lost() {
        let guard = CloseGuard::default();
        guard.set_close_to_tray(true);
        assert_eq!(guard.on_terminate_requested(), OnTerminate::End);

        guard.set(true);
        assert_eq!(guard.on_terminate_requested(), OnTerminate::Ask);
        // Asked again while the question is on screen: still refused.
        assert_eq!(guard.on_terminate_requested(), OnTerminate::Ask);

        guard.release();
        assert_eq!(guard.on_terminate_requested(), OnTerminate::End);
    }

    /// The watchdog exists for a renderer that wedged while something was unsaved: nothing
    /// acknowledges the interception, so the window has to be released rather than held shut
    /// until Task Manager.
    #[test]
    fn an_unacknowledged_attempt_can_be_released() {
        let guard = CloseGuard::default();
        guard.set(true);
        let attempt = guard.begin_attempt();

        assert!(!guard.acknowledged(attempt));
        guard.release();
        assert!(!guard.should_intercept());
    }

    /// The overlay is hidden whatever the guard says, even once the operator has chosen to
    /// quit: the quit itself never asks it to close.
    #[test]
    fn closing_the_overlay_hides_it_and_never_destroys_it() {
        let guard = CloseGuard::default();
        assert_eq!(guard.on_close_requested(OVERLAY_LABEL), OnClose::Hide);
        guard.set(true);
        assert_eq!(guard.on_close_requested(OVERLAY_LABEL), OnClose::Hide);
        guard.confirm();
        assert_eq!(guard.on_close_requested(OVERLAY_LABEL), OnClose::Hide);
    }

    #[test]
    fn closing_the_operator_window_asks_only_while_something_would_be_lost() {
        let guard = CloseGuard::default();
        assert_eq!(guard.on_close_requested(OPERATOR_LABEL), OnClose::Close);
        guard.set(true);
        assert_eq!(guard.on_close_requested(OPERATOR_LABEL), OnClose::Ask);
        guard.confirm();
        assert_eq!(guard.on_close_requested(OPERATOR_LABEL), OnClose::Close);
    }

    /// A second click on the window's X while the prompt is already up must not be satisfied
    /// by the acknowledgement the first one got — its watchdog would then close the window
    /// out from under the prompt, taking the unsaved transcript with it.
    #[test]
    fn every_attempt_needs_its_own_acknowledgement() {
        let guard = CloseGuard::default();
        guard.set(true);

        let first = guard.begin_attempt();
        guard.ack();
        assert!(guard.acknowledged(first));

        let second = guard.begin_attempt();
        assert!(!guard.acknowledged(second));

        guard.ack();
        assert!(guard.acknowledged(second));
    }
}
