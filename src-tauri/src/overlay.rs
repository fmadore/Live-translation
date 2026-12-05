//! Caption-overlay window behaviour: z-order and activation.
//!
//! `alwaysOnTop` only places the overlay in the OS "topmost" band — it does not win that
//! band. Any other topmost window (Zoom's meeting controls, a Teams call, a PowerPoint
//! slideshow, a browser in presentation mode) is drawn above the overlay as soon as it is
//! activated, which is exactly when captions matter most. So the overlay is re-raised to the
//! top of the topmost band on a short timer while it is visible.
//!
//! On Windows the overlay is also marked no-activate while it is click-through, so raising
//! it can never pull focus away from the presenter's application. That flag is cleared in
//! "Move overlay" mode, where the window has to be focusable to be dragged and resized.
//!
//! macOS has no such contest within a band, only window levels: the overlay is put once at the
//! screen-saver level, above other applications' floating panels and full-screen windows, and
//! allowed into every Space and beside full-screen apps (Keynote, PowerPoint, a browser in full
//! screen). It stays when the operator hides the app (⌘H). So there is no raising timer on
//! macOS; the level holds. While click-through it cannot become the key window, so showing or
//! raising it never takes the keyboard from the presenter's application.
//!
//! On Linux the overlay keeps Tauri's always-on-top flag (re-asserted by the same timer) and,
//! while click-through, refuses focus (GTK's `accept-focus`), as on macOS. An X11 window
//! manager honours both. Wayland gives an application no say over stacking: whether the
//! overlay stays on top there is the compositor's choice (`docs/linux.md`).

use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, WebviewWindow};

pub const OVERLAY_LABEL: &str = "overlay";

/// What the overlay tells the operator window, carried on `events::OVERLAY_STATE`. Mirrors
/// `OverlayStateMsg` in `src/lib/types.ts`.
///
/// The overlay may not emit events itself (issue #31, B4): with `emit` it could pass for the
/// core and send a `tray-command` that stops a billable session, or captions that end up in
/// the transcript. So it hands this to `report_overlay_state`, and the core sends it on. A
/// closed set of fields, and anything else is refused, so the overlay can say only what this
/// struct can carry.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OverlayState {
    /// False when the overlay left move mode by itself (its Lock button, Enter or Escape).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interactive: Option<bool>,
    /// True once the region has been locked into place from the overlay.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub placed: Option<bool>,
    /// A caption size chosen from the overlay's own toolbar or keys.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font_size: Option<f64>,
    /// The overlay's listeners are in place: the operator window answers with a whole
    /// configuration, so an overlay that loaded late (a cold start, a WebView2 reload) is not
    /// left without the caption languages it missed (U5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ready: Option<bool>,
    /// How many times the overlay has left move mode by itself. The operator window hands the
    /// last count it heard back with each push, so the overlay can tell a push to stay in move
    /// mode that was sent before its own Lock reached the operator, and ignore it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub move_exits: Option<u32>,
    /// Whether the overlay is showing, when the core showed or hid it without the operator
    /// window asking: Alt+F4 on the overlay hides it (B3). The core's to say, never the
    /// overlay's, so it is not read from `report_overlay_state` — a report carrying it is
    /// refused like any other unknown field.
    #[serde(skip_deserializing, skip_serializing_if = "Option::is_none")]
    pub visible: Option<bool>,
    /// How the caption rows fit the overlay window, sent when it changes while captions are
    /// drawn, so the operator window can say when they are drawn smaller than chosen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fit: Option<OverlayFit>,
}

/// How the overlay's caption rows fit its window (`fitRows` in `src/lib/captionLayout.ts`).
/// Mirrors `OverlayFit` in `src/lib/types.ts`. Numbers and flags only: nothing the overlay can
/// put here reaches the operator window as text.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OverlayFit {
    /// The size the rows are drawn at, in px.
    pub font_size: f64,
    /// How many rows are on screen; 0 once the session stops.
    pub rows: u8,
    /// Drawn smaller than the chosen size.
    pub squeezed: bool,
    /// The original speech is switched on but has no room under the translations.
    pub original_hidden: bool,
    /// False when even the smallest size has no room for a line.
    pub room: bool,
}

impl OverlayState {
    /// The overlay was hidden by the core: what the operator window's Show/Hide toggle and the
    /// tray menu need to hear so they offer Show.
    pub fn hidden() -> Self {
        Self {
            visible: Some(false),
            ..Self::default()
        }
    }
}

/// How often the overlay is re-raised within the topmost band. Short enough that a newly
/// activated topmost window never covers the captions for a noticeable time, and cheap
/// enough to run for the whole session (a z-order-only `SetWindowPos`).
const RAISE_INTERVAL: Duration = Duration::from_millis(500);

/// Raise the overlay to the top of the always-on-top band without activating it.
pub fn raise(window: &WebviewWindow) {
    #[cfg(target_os = "macos")]
    {
        // AppKit only on the main thread; the commands that call this run off it.
        let target = window.clone();
        if window
            .run_on_main_thread(move || macos::float(&target))
            .is_ok()
        {
            return;
        }
    }

    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSENDCHANGING,
            SWP_NOSIZE, SetWindowPos,
        };

        if let Ok(hwnd) = window.hwnd() {
            // SAFETY: `hwnd` is a live handle to a window owned by this process. The call
            // only reorders it (NOMOVE | NOSIZE) and never activates it (NOACTIVATE), so it
            // cannot steal focus from the slides.
            unsafe {
                SetWindowPos(
                    hwnd.0 as _,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE
                        | SWP_NOSIZE
                        | SWP_NOACTIVATE
                        | SWP_NOOWNERZORDER
                        | SWP_NOSENDCHANGING,
                );
            }
            return;
        }
    }

    // Other platforms — and Windows if the handle is unavailable: re-assert the Tauri flag.
    let _ = window.set_always_on_top(true);
}

/// Keep the overlay out of the activation chain (Windows `WS_EX_NOACTIVATE`).
///
/// Enabled together with click-through so the repeated raises stay invisible to the user;
/// disabled in move mode so the window can take focus to be dragged.
pub fn set_no_activate(window: &WebviewWindow, enabled: bool) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GWL_EXSTYLE, GetWindowLongPtrW, SetWindowLongPtrW, WS_EX_NOACTIVATE,
        };

        if let Ok(hwnd) = window.hwnd() {
            // SAFETY: `hwnd` is a live handle to a window owned by this process; only the
            // extended-style bit for activation is flipped, everything else is preserved.
            unsafe {
                let hwnd = hwnd.0 as _;
                let current = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
                #[expect(
                    clippy::cast_possible_wrap,
                    reason = "0x0800_0000 is clear of the sign bit"
                )]
                let bit = WS_EX_NOACTIVATE as isize;
                let next = if enabled {
                    current | bit
                } else {
                    current & !bit
                };
                if next != current {
                    SetWindowLongPtrW(hwnd, GWL_EXSTYLE, next);
                }
            }
        }
    }

    // macOS: a window that cannot become key takes no keystrokes and never pulls the
    // keyboard from the slides, which is what no-activate gives on Windows. Tao's `focusable`
    // flag is that, through `canBecomeKeyWindow`. On Linux the same flag is GTK's
    // `accept-focus`, which an X11 window manager honours when it maps or raises the window.
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    {
        if let Err(error) = window.set_focusable(!enabled) {
            tracing::warn!("could not change whether the overlay takes focus: {error}");
        }
    }

    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        let _ = (window, enabled);
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use std::sync::OnceLock;

    use objc2::runtime::{AnyClass, AnyObject, Bool, ClassBuilder, Sel};
    use objc2::{ClassType, MainThreadMarker, sel};
    use objc2_app_kit::{
        NSPanel, NSScreenSaverWindowLevel, NSWindow, NSWindowCollectionBehavior, NSWindowStyleMask,
    };
    use tauri::WebviewWindow;

    /// Put the overlay above other applications' windows, full-screen ones included, in
    /// every Space, and bring it to the front of its level if it is showing. Public AppKit
    /// only. Main thread.
    pub(super) fn float(window: &WebviewWindow) {
        let Some(_main) = MainThreadMarker::new() else {
            tracing::warn!("overlay level not set: not on the main thread");
            return;
        };
        let Ok(pointer) = window.ns_window() else {
            return;
        };
        // SAFETY: Tauri hands out the live `NSWindow` of a window this process owns, and this
        // runs on the main thread (checked above), where AppKit may be called. The reference
        // does not outlive the call.
        let ns_window: &NSWindow = unsafe { &*pointer.cast::<NSWindow>() };
        make_panel(ns_window);
        ns_window.setLevel(NSScreenSaverWindowLevel);
        ns_window.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::FullScreenAuxiliary
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::IgnoresCycle,
        );
        // ⌘H hides the operator window, not the captions the room is reading.
        ns_window.setCanHide(false);
        if ns_window.isVisible() {
            // Front of its level without activating the app or making the window key.
            ns_window.orderFrontRegardless();
        }
    }

    /// The name tao gives the class of every window it makes, and of the ivar in which it
    /// keeps whether the window may become key (`set_focusable`). WebKit observes the window
    /// of a web view, so by the time the overlay is floated its class is the subclass
    /// key-value observing makes, with the same layout.
    const TAO_CLASSES: [&str; 2] = ["TaoWindow", "NSKVONotifying_TaoWindow"];
    const FOCUSABLE: &std::ffi::CStr = c"focusable";

    /// Turn the overlay into a non-activating panel, once.
    ///
    /// The first run on a real Mac found the overlay gone whenever another application was
    /// in full screen (a slideshow, a presentation, a full-screen browser): for an
    /// application with a Dock icon, macOS lets a plain window into another application's
    /// full-screen Space only if it is a non-activating panel, whatever its level and
    /// collection behaviour. Tauri makes every window a `TaoWindow`, an `NSWindow` subclass,
    /// so the overlay's class is switched to an `NSPanel` subclass that keeps what tao's adds:
    /// the `focusable` ivar, which tao writes in `set_focusable`, and `canBecomeKeyWindow` and
    /// `canBecomeMainWindow` answering from it. tao's other override, `sendEvent:`, only
    /// serves windows moved by their background, which the overlay is not.
    ///
    /// Done only when the two classes lay instances out alike (`NSPanel` adds nothing to
    /// `NSWindow`'s size, and the ivar falls at the same offset); otherwise the overlay stays
    /// a window and keeps the old behaviour. The window then leaves WebKit's key-value
    /// observing subclass: tried with a web view in a prototype on macOS 26 (reload, close,
    /// quit), and in the app, the overlay keeps drawing and placing captions.
    fn make_panel(ns_window: &NSWindow) {
        let object: &AnyObject = ns_window.as_ref();
        let current = object.class();
        if !current
            .name()
            .to_str()
            .is_ok_and(|name| TAO_CLASSES.contains(&name))
        {
            // Already a panel, or not a window tao made.
            tracing::debug!(class = ?current.name(), "overlay left as it is");
            return;
        }
        let Some(panel) = panel_class() else {
            tracing::warn!("overlay stays a window: the panel class could not be made");
            return;
        };
        let same_layout = current.instance_size() == panel.instance_size()
            && match (
                current.instance_variable(FOCUSABLE),
                panel.instance_variable(FOCUSABLE),
            ) {
                (Some(ours), Some(theirs)) => ours.offset() == theirs.offset(),
                _ => false,
            };
        if !same_layout {
            tracing::warn!("overlay stays a window: tao's window and the panel differ in layout");
            return;
        }
        // SAFETY: both classes descend from `NSWindow` and lay instances out the same way
        // (checked above), so the object's memory is a valid instance of either; this runs on
        // the main thread, before anything else could be calling into the window.
        unsafe {
            objc2::ffi::object_setClass(std::ptr::from_ref(object).cast_mut(), panel);
        }
        ns_window.setStyleMask(ns_window.styleMask() | NSWindowStyleMask::NonactivatingPanel);
        // SAFETY: the object is now an instance of an `NSPanel` subclass.
        let panel: &NSPanel = unsafe { &*std::ptr::from_ref(ns_window).cast::<NSPanel>() };
        // A panel hides when its application is not frontmost unless told otherwise; the
        // captions must stay while the slides are in front.
        panel.setHidesOnDeactivate(false);
        tracing::info!("overlay is a non-activating panel");
    }

    /// `NSPanel`, plus tao's `focusable` ivar and the two methods that read it.
    fn panel_class() -> Option<&'static AnyClass> {
        static CLASS: OnceLock<Option<&'static AnyClass>> = OnceLock::new();
        *CLASS.get_or_init(|| {
            let mut builder = ClassBuilder::new(c"LiveTranslationOverlayPanel", NSPanel::class())?;
            builder.add_ivar::<Bool>(FOCUSABLE);
            // SAFETY: both methods take the receiver and selector and return a `BOOL`, as
            // `canBecomeKeyWindow` and `canBecomeMainWindow` do.
            unsafe {
                builder.add_method(
                    sel!(canBecomeKeyWindow),
                    focusable as extern "C-unwind" fn(_, _) -> _,
                );
                builder.add_method(
                    sel!(canBecomeMainWindow),
                    focusable as extern "C-unwind" fn(_, _) -> _,
                );
            }
            Some(builder.register())
        })
    }

    extern "C-unwind" fn focusable(this: &AnyObject, _: Sel) -> Bool {
        match this.class().instance_variable(FOCUSABLE) {
            // SAFETY: the ivar was declared as a `Bool` on this class.
            Some(ivar) => unsafe { *ivar.load::<Bool>(this) },
            None => Bool::NO,
        }
    }
}

/// Start the background loop that keeps the overlay on top of every other window.
///
/// Runs for the lifetime of the app and stops if the overlay window is destroyed. Raising
/// happens on the main thread, where window handles are safe to touch.
pub fn spawn_topmost_keeper(app: &AppHandle) {
    // The window level set by `raise` holds on macOS; a timer would only spend power.
    if cfg!(target_os = "macos") {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut ticker = tokio::time::interval(RAISE_INTERVAL);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            ticker.tick().await;
            let Some(window) = app.get_webview_window(OVERLAY_LABEL) else {
                break;
            };
            // One hop to the main thread per tick. The visibility check runs there too, where
            // Tauri answers it inline instead of with a second blocking round trip. A hidden
            // overlay has nothing to cover, so it skips the raise.
            let _ = app.run_on_main_thread(move || {
                if window.is_visible().unwrap_or(false) {
                    raise(&window);
                }
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_overlay_state_crosses_in_the_interface_shape() {
        let state: OverlayState = serde_json::from_str(
            r#"{"interactive":false,"placed":true,"fontSize":42,"moveExits":3}"#,
        )
        .unwrap();
        assert_eq!(
            state,
            OverlayState {
                interactive: Some(false),
                placed: Some(true),
                font_size: Some(42.0),
                move_exits: Some(3),
                ..OverlayState::default()
            }
        );
        let ready: OverlayState = serde_json::from_str(r#"{"ready":true}"#).unwrap();
        assert_eq!(ready.ready, Some(true));
        assert_eq!(serde_json::to_string(&ready).unwrap(), r#"{"ready":true}"#);
        // Sent on with only the fields that were given.
        let font_only = OverlayState {
            font_size: Some(40.0),
            ..OverlayState::default()
        };
        assert_eq!(
            serde_json::to_string(&font_only).unwrap(),
            r#"{"fontSize":40.0}"#
        );
    }

    /// The fit crosses whole, in the interface's shape, and nothing else rides along in it.
    #[test]
    fn the_caption_fit_crosses_in_the_interface_shape() {
        let state: OverlayState = serde_json::from_str(
            r#"{"fit":{"fontSize":20,"rows":4,"squeezed":true,"originalHidden":true,"room":true}}"#,
        )
        .unwrap();
        assert_eq!(
            state.fit,
            Some(OverlayFit {
                font_size: 20.0,
                rows: 4,
                squeezed: true,
                original_hidden: true,
                room: true,
            })
        );
        for payload in [
            r#"{"fit":{"fontSize":20,"rows":4,"squeezed":true,"originalHidden":false}}"#,
            r#"{"fit":{"fontSize":20,"rows":4,"squeezed":true,"originalHidden":false,"room":true,"text":"x"}}"#,
            r#"{"fit":{"fontSize":20,"rows":-1,"squeezed":true,"originalHidden":false,"room":true}}"#,
        ] {
            assert!(
                serde_json::from_str::<OverlayState>(payload).is_err(),
                "{payload}"
            );
        }
    }

    /// B3: after Alt+F4 the operator window hears that the overlay is hidden, and nothing else.
    #[test]
    fn a_hidden_overlay_is_announced_as_hidden_only() {
        assert_eq!(
            serde_json::to_string(&OverlayState::hidden()).unwrap(),
            r#"{"visible":false}"#
        );
    }

    /// The point of routing it through the core: the overlay can say what this struct carries
    /// and nothing else.
    #[test]
    fn the_overlay_can_report_nothing_it_was_not_given_a_field_for() {
        for payload in [
            r#"{"interactive":false,"stopSession":true}"#,
            r#"{"event":"tray-command","payload":"stop-session"}"#,
            r#"{"fontSize":"large"}"#,
            // Visibility is the core's to report, not the overlay's.
            r#"{"visible":true}"#,
            r#"{"interactive":false,"visible":false}"#,
        ] {
            assert!(
                serde_json::from_str::<OverlayState>(payload).is_err(),
                "{payload}"
            );
        }
    }
}
