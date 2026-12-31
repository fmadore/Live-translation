//! Caption-overlay window behaviour: z-order and activation.
//!
//! `alwaysOnTop` only places the overlay in the OS "topmost" band — it does not win that
//! band. Any other topmost window (Zoom's meeting controls, a Teams call, a PowerPoint
//! slideshow, a browser in presentation mode) is drawn above the overlay as soon as it is
//! activated, which is exactly when captions matter most. So on Windows the overlay is re-raised
//! to the top of the topmost band on a short timer while it is visible.
//!
//! On Windows the overlay is also marked no-activate while it is click-through, and shown and
//! raised without being activated (`windows_impl`), so it never pulls focus away from the
//! presenter's application. That flag is cleared in "Move overlay" mode, where the window has to
//! be focusable to be dragged and resized.
//!
//! macOS has no such contest within a band, only window levels: the overlay is put once at the
//! screen-saver level, above other applications' floating panels and full-screen windows, and
//! allowed into every Space and beside full-screen apps (Keynote, PowerPoint, a browser in full
//! screen). It stays when the operator hides the app (⌘H). So there is no raising timer on
//! macOS; the level holds. While click-through it cannot become the key window, so showing or
//! raising it never takes the keyboard from the presenter's application.
//!
//! On Linux the overlay also refuses focus while click-through (GTK's `accept-focus`), and under
//! X11 it is then out of the window manager's hands: KDE's, among others, puts a focused
//! full-screen window in front of one that is only always on top (`linux_impl`). It stays in
//! front without a timer. Wayland gives an application no say over stacking: whether the overlay
//! stays on top there is the compositor's choice (`docs/linux.md`).

use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Webview, WebviewWindow};

use crate::errors::{AppError, id};
use crate::lifecycle::OPERATOR_LABEL;

#[cfg(target_os = "linux")]
mod linux_impl;
#[cfg(windows)]
mod windows_impl;

pub const OVERLAY_LABEL: &str = "overlay";
/// The second overlay, on another display: there only while it is switched on
/// (`placement::second`).
pub const SECOND_OVERLAY_LABEL: &str = "overlay-2";

pub fn is_overlay(label: &str) -> bool {
    [OVERLAY_LABEL, SECOND_OVERLAY_LABEL].contains(&label)
}

/// The overlays there are: the first, then the second while it is switched on.
pub fn all(app: &AppHandle) -> Vec<WebviewWindow> {
    [OVERLAY_LABEL, SECOND_OVERLAY_LABEL]
        .iter()
        .filter_map(|label| app.get_webview_window(label))
        .collect()
}

/// Show an overlay, in front, or hide it.
pub fn show(window: &WebviewWindow, visible: bool) -> Result<(), AppError> {
    let done = if visible {
        appear(window)
    } else {
        window.hide()
    };
    done.map_err(|error| AppError::with(id::OVERLAY_WINDOW, error))?;
    if visible {
        raise(window);
    }
    Ok(())
}

/// Put an overlay on the screen, never with the keyboard: it is shown over slides in full screen,
/// which have to go on hearing their keys and the clicker.
#[cfg(windows)]
fn appear(window: &WebviewWindow) -> tauri::Result<()> {
    let target = window.clone();
    window.run_on_main_thread(move || {
        let show = || {
            if let Err(error) = target.show() {
                tracing::warn!("could not show the overlay: {error}");
            }
        };
        match target.hwnd() {
            Ok(hwnd) => windows_impl::without_activating(hwnd.0 as _, show),
            Err(_) => show(),
        }
    })
}

/// Elsewhere a click-through overlay cannot take the keyboard (`set_no_activate`).
#[cfg(not(windows))]
fn appear(window: &WebviewWindow) -> tauri::Result<()> {
    window.show()
}

/// Hide every overlay, as Hide overlay does: one button shows and hides them all.
pub fn hide_all(app: &AppHandle) -> tauri::Result<()> {
    all(app).iter().try_for_each(WebviewWindow::hide)
}

/// The window that calls one of the overlays' own commands, which is the one it acts on. Only
/// the overlays are granted those (`capabilities/overlay.json`); any other caller is refused here
/// as well.
pub fn itself(caller: WebviewWindow) -> Result<WebviewWindow, AppError> {
    if is_overlay(caller.label()) {
        return Ok(caller);
    }
    Err(AppError::with(
        id::OVERLAY_WINDOW,
        "Only a caption overlay may do this, and to itself",
    ))
}

/// The overlay meant by a command that the operator window may call as well.
pub fn meant(caller: &WebviewWindow, second: Option<bool>) -> Result<WebviewWindow, AppError> {
    caller
        .get_webview_window(meant_by(caller.label(), second.unwrap_or(false)))
        .ok_or_else(|| AppError::with(id::OVERLAY_WINDOW, "Overlay unavailable"))
}

/// The operator window says which overlay it means. An overlay always means itself: whatever it
/// says, it cannot reach the other one.
fn meant_by(caller: &str, second: bool) -> &str {
    if is_overlay(caller) {
        caller
    } else if second {
        SECOND_OVERLAY_LABEL
    } else {
        OVERLAY_LABEL
    }
}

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
    /// True when the second overlay reports. The core's to say, from the window that called, and
    /// refused like `visible` in a report.
    #[serde(skip_deserializing, skip_serializing_if = "Option::is_none")]
    pub second: Option<bool>,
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

    /// The report of the overlay labelled `label`.
    pub fn said_by(self, label: &str) -> Self {
        Self {
            second: (label == SECOND_OVERLAY_LABEL).then_some(true),
            ..self
        }
    }
}

/// Make a new overlay window what it is for the captions: click-through, never in the way of the
/// keyboard, and in front of the slides. All in one turn of the main thread.
pub fn prepare(window: &WebviewWindow) -> Result<(), AppError> {
    let target = window.clone();
    window
        .run_on_main_thread(move || {
            if let Err(error) = set_click_through(&target, true) {
                tracing::warn!("could not make the overlay click-through: {error}");
            }
            raise(&target);
        })
        .map_err(|error| AppError::with(id::OVERLAY_WINDOW, error))
}

/// Let clicks through an overlay to the slides behind it, as it is for the captions, or take
/// them, in move mode.
///
/// Click-through and no-activate go together: while captioning the overlay must never take focus,
/// but in move mode it has to in order to be dragged.
pub fn set_click_through(window: &WebviewWindow, enabled: bool) -> Result<(), AppError> {
    ignore_clicks(window, enabled).map_err(|error| AppError::with(id::OVERLAY_WINDOW, error))?;
    set_no_activate(window, enabled);
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn ignore_clicks(window: &WebviewWindow, enabled: bool) -> tauri::Result<()> {
    window.set_ignore_cursor_events(enabled)
}

/// Under Wayland, tao's own does not last (`linux_impl::set_click_through`).
#[cfg(target_os = "linux")]
fn ignore_clicks(window: &WebviewWindow, enabled: bool) -> tauri::Result<()> {
    let target = window.clone();
    window.run_on_main_thread(move || linux_impl::set_click_through(&target, enabled))
}

/// How often the overlay is re-raised within the topmost band. Short enough that a newly
/// activated topmost window never covers the captions for a noticeable time, and cheap
/// enough to run for the whole session (a z-order-only `SetWindowPos`).
const RAISE_INTERVAL: Duration = Duration::from_millis(500);

/// Raise the overlay to the top of the always-on-top band without activating it. On the main
/// thread, which owns the window: the commands that call this run off it.
pub fn raise(window: &WebviewWindow) {
    #[cfg(any(windows, target_os = "macos"))]
    {
        let target = window.clone();
        #[cfg(windows)]
        let raise = move || match target.hwnd() {
            Ok(hwnd) => windows_impl::raise(hwnd.0 as _),
            Err(_) => {
                let _ = target.set_always_on_top(true);
            }
        };
        #[cfg(target_os = "macos")]
        let raise = move || macos::float(&target);
        if window.run_on_main_thread(raise).is_ok() {
            return;
        }
    }

    // A main thread that is gone; or Linux, where a window put on the screen is in front already
    // and only one left to the window manager needs the flag.
    let _ = window.set_always_on_top(true);
}

/// Give `window` and its webview keyboard focus so keys reach the page straight away without an
/// extra click (entering move mode, where Arrow keys, Enter and Escape act on the overlay, or
/// returning keyboard focus to the operator window when move mode ends).
pub(super) fn focus_window(window: &WebviewWindow) {
    if let Err(error) = window.set_focus() {
        tracing::warn!("could not focus {}: {error}", window.label());
    }
    let webview: &Webview = window.as_ref();
    if let Err(error) = webview.set_focus() {
        tracing::warn!("could not focus webview for {}: {error}", window.label());
    }
}

/// Keep the overlay out of the activation chain while click-through, and focus it when entering
/// move mode so Arrow keys, Enter and Escape act on the overlay straight away (#441). When
/// click-through returns while the overlay still holds focus (Enter, Escape, or its Lock button),
/// hand focus back to the operator window so macOS resigns key status from the non-focusable
/// panel and the keyboard stays with the app.
fn set_no_activate(window: &WebviewWindow, enabled: bool) {
    let target = window.clone();
    let run = move || {
        // Checked before `set_focusable(false)` so we know whether the overlay currently owns
        // the keyboard; during startup (`prepare`) or when the operator clicked Done in its own
        // window, this is false and focus is left alone.
        let was_focused = enabled && target.is_focused().unwrap_or(false);

        // Tao's `focusable` flag. On Windows it is `WS_EX_NOACTIVATE`, which tao then keeps when
        // it writes the window's styles anew, as it does to show or hide it; set beside tao, it
        // would be gone after that. On macOS a window that cannot become key
        // (`canBecomeKeyWindow`) takes no keystrokes and never pulls the keyboard from the
        // slides. On Linux it is GTK's `accept-focus`, which an X11 window manager honours when
        // it maps or raises the window.
        if let Err(error) = target.set_focusable(!enabled) {
            tracing::warn!("could not change whether the overlay takes focus: {error}");
        }

        // After the flags above, which the window manager reads as it takes the window back.
        // On X11, leaving unmanaged mode remaps the window asynchronously, so `linux_impl`
        // handles focusing once the managed window is back on screen; elsewhere (Wayland,
        // Windows, macOS) we focus it right here, after `set_focusable(true)` has taken effect.
        #[cfg(target_os = "linux")]
        let deferred_focus = linux_impl::set_unmanaged(&target, enabled);
        #[cfg(not(target_os = "linux"))]
        let deferred_focus = false;

        if !enabled && !deferred_focus {
            focus_window(&target);
        } else if was_focused
            && let Some(operator) = target.get_webview_window(OPERATOR_LABEL)
            && operator.is_visible().unwrap_or(false)
            && !operator.is_minimized().unwrap_or(false)
        {
            focus_window(&operator);
        }
    };

    if let Err(error) = window.run_on_main_thread(run) {
        tracing::warn!("could not update overlay focus state: {error}");
    }
}

#[cfg(target_os = "macos")]
mod macos {
    use std::ffi::CString;
    use std::sync::OnceLock;

    use objc2::runtime::{AnyClass, AnyObject};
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

    /// The name tao gives the class of every window it makes. WebKit observes the window of a
    /// web view, so by the time the overlay is floated its class is the subclass key-value
    /// observing makes (`NSKVONotifying_TaoWindow`), which adds no instance variables.
    const TAO_CLASS: &str = "TaoWindow";

    /// Turn the overlay into a non-activating panel, once.
    ///
    /// The first run on a real Mac found the overlay gone whenever another application was
    /// in full screen (a slideshow, a presentation, a full-screen browser): for an
    /// application with a Dock icon, macOS lets a plain window into another application's
    /// full-screen Space only if it is a non-activating panel, whatever its level and
    /// collection behaviour. Tauri makes every window a `TaoWindow`, an `NSWindow` subclass,
    /// so the overlay's class is switched to an `NSPanel` subclass that keeps what tao's adds:
    /// its instance variables, at the same offsets, which tao writes in `set_focusable`, and
    /// tao's own `canBecomeKeyWindow` and `canBecomeMainWindow`, which answer from them.
    /// tao's other overrides are left out: `sendEvent:` only serves windows moved by their
    /// background, which the overlay is not, and `setStyleMask:` sends to `NSWindow`'s
    /// implementation, which would skip `NSPanel`'s when the panel's style is set below.
    ///
    /// The panel copies tao's layout rather than naming its ivars, because tao changes how it
    /// declares them: 0.37.1 had one `BOOL` named `focusable`, 0.37.3 (`define_class!`) a
    /// struct named `ivars` and a `drop_flag`, and naming the first made 1.17.0 to 1.18.0
    /// skip the panel without anyone noticing. tao reads its ivars at offsets fixed when its
    /// class was registered, so what matters is that every one of them sits at the same
    /// offset in the panel, which is checked; otherwise the overlay stays a window and keeps
    /// the old behaviour. The window then leaves WebKit's key-value observing subclass: tried
    /// with a web view in a prototype on macOS 26 (reload, close, quit), and in the app, the
    /// overlay keeps drawing and placing captions.
    fn make_panel(ns_window: &NSWindow) {
        let object: &AnyObject = ns_window.as_ref();
        let current = object.class();
        let Some(tao) = tao_class(current) else {
            // Already a panel, or not a window tao made.
            tracing::debug!(class = ?current.name(), "overlay left as it is");
            return;
        };
        let Some(panel) = panel_class(tao) else {
            tracing::warn!("overlay stays a window: the panel class could not be made");
            return;
        };
        if !same_layout(current, panel) || !same_layout(tao, panel) {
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

    /// tao's own window class: `class` itself or the key-value observing subclass of it.
    fn tao_class(class: &AnyClass) -> Option<&AnyClass> {
        let is_tao = |class: &AnyClass| class.name().to_str() == Ok(TAO_CLASS);
        if is_tao(class) {
            return Some(class);
        }
        let parent = class.superclass()?;
        let observing = class
            .name()
            .to_str()
            .is_ok_and(|name| name.strip_prefix("NSKVONotifying_") == Some(TAO_CLASS));
        (observing && is_tao(parent)).then_some(parent)
    }

    /// Whether instances of `panel` have the size of `window`'s and every instance variable
    /// `window`'s class and its subclasses up to `NSWindow` declare, at the same offset.
    fn same_layout(window: &AnyClass, panel: &AnyClass) -> bool {
        if window.instance_size() != panel.instance_size() {
            return false;
        }
        own_ivars(window).iter().all(|(name, offset, _)| {
            panel
                .instance_variable(name)
                .is_some_and(|ivar| ivar.offset() == *offset)
        })
    }

    /// The instance variables declared below `NSWindow` (tao's, in practice), with their
    /// offsets and type encodings, by offset.
    fn own_ivars(class: &AnyClass) -> Vec<(CString, isize, CString)> {
        let mut ivars = Vec::new();
        let mut next = Some(class);
        while let Some(class) = next {
            if class == NSWindow::class() {
                break;
            }
            ivars.extend(class.instance_variables().iter().map(|ivar| {
                (
                    ivar.name().to_owned(),
                    ivar.offset(),
                    ivar.type_encoding().to_owned(),
                )
            }));
            next = class.superclass();
        }
        ivars.sort_by_key(|(_, offset, _)| *offset);
        ivars
    }

    /// `NSPanel`, plus tao's instance variables at their offsets and tao's two methods that
    /// read them. Made once, from the first tao class seen.
    fn panel_class(tao: &AnyClass) -> Option<&'static AnyClass> {
        static CLASS: OnceLock<Option<&'static AnyClass>> = OnceLock::new();
        *CLASS.get_or_init(|| {
            let ivars = own_ivars(tao);
            let end = tao.instance_size();
            // SAFETY: the runtime is given a live superclass and a fresh, NUL-terminated name;
            // the pair is either registered below or disposed of.
            let class = unsafe {
                objc2::ffi::objc_allocateClassPair(
                    NSPanel::class(),
                    c"LiveTranslationOverlayPanel".as_ptr(),
                    0,
                )
            };
            if class.is_null() {
                return None;
            }
            for (index, (name, offset, encoding)) in ivars.iter().enumerate() {
                // Each ivar spans up to the next one (the last up to the end of the instance),
                // so the panel's instances end where tao's do; the alignment is the largest
                // that the offset allows, so the runtime places it at that very offset when
                // the one before ends there. Whether it did is checked after registration.
                let following = ivars
                    .get(index + 1)
                    .map_or(end, |(_, next, _)| usize::try_from(*next).unwrap_or(0));
                let start = usize::try_from(*offset).ok()?;
                let size = following.checked_sub(start).filter(|size| *size > 0)?;
                let alignment = u8::try_from(start.trailing_zeros().min(3)).unwrap_or(0);
                // SAFETY: `class` is allocated and not yet registered; the name and the type
                // encoding are NUL-terminated. Nothing but tao's methods reads these bytes.
                let added = unsafe {
                    objc2::ffi::class_addIvar(
                        class,
                        name.as_ptr(),
                        size,
                        alignment,
                        encoding.as_ptr(),
                    )
                };
                if !added.as_bool() {
                    // SAFETY: allocated above and never registered.
                    unsafe { objc2::ffi::objc_disposeClassPair(class) };
                    return None;
                }
            }
            for selector in [sel!(canBecomeKeyWindow), sel!(canBecomeMainWindow)] {
                let Some(method) = tao.instance_method(selector) else {
                    continue;
                };
                // SAFETY: the implementation and its type encoding come from tao's class, an
                // `NSWindow` subclass like this one, and read only the ivars copied above.
                unsafe {
                    objc2::ffi::class_addMethod(
                        class,
                        selector,
                        method.implementation(),
                        objc2::ffi::method_getTypeEncoding(method),
                    );
                }
            }
            // SAFETY: allocated above, with its ivars and methods added.
            unsafe { objc2::ffi::objc_registerClassPair(class) };
            // SAFETY: a registered class lives for the rest of the process.
            Some(unsafe { &*class })
        })
    }
}

/// Start the background loop that keeps the overlays on top of every other window.
///
/// Windows only. Runs for the lifetime of the app and stops once no overlay window is left.
/// Raising happens on the main thread, where window handles are safe to touch.
pub fn spawn_topmost_keeper(app: &AppHandle) {
    // The window level set by `raise` holds on macOS, and the overlay stays in front by itself
    // under X11, where raising it again would also lift it over a locked screen (`linux_impl`).
    if !cfg!(windows) {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut ticker = tokio::time::interval(RAISE_INTERVAL);
        ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            ticker.tick().await;
            let windows = all(&app);
            if windows.is_empty() {
                break;
            }
            // One hop to the main thread per tick. The visibility check runs there too, where
            // Tauri answers it inline instead of with a second blocking round trip. A hidden
            // overlay has nothing to cover, so it skips the raise.
            let _ = app.run_on_main_thread(move || {
                for window in windows {
                    if window.is_visible().unwrap_or(false) {
                        raise(&window);
                    }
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
            // So is which overlay it is: neither can pass for the other.
            r#"{"second":true}"#,
            r#"{"placed":true,"second":false}"#,
        ] {
            assert!(
                serde_json::from_str::<OverlayState>(payload).is_err(),
                "{payload}"
            );
        }
    }

    /// The first overlay's reports are what they were with a single one.
    #[test]
    fn a_report_says_when_it_is_the_second_overlay_s() {
        let sent = |label| {
            let report = OverlayState {
                placed: Some(true),
                ..OverlayState::default()
            };
            serde_json::to_string(&report.said_by(label)).unwrap()
        };
        assert_eq!(sent(OVERLAY_LABEL), r#"{"placed":true}"#);
        assert_eq!(
            sent(SECOND_OVERLAY_LABEL),
            r#"{"placed":true,"second":true}"#
        );
    }

    /// Each overlay moves, measures and locks itself, never the other one.
    #[test]
    fn an_overlay_means_itself_and_the_operator_window_says_which() {
        for second in [false, true] {
            assert_eq!(meant_by(OVERLAY_LABEL, second), OVERLAY_LABEL);
            assert_eq!(meant_by(SECOND_OVERLAY_LABEL, second), SECOND_OVERLAY_LABEL);
        }
        assert_eq!(meant_by(OPERATOR_LABEL, false), OVERLAY_LABEL);
        assert_eq!(meant_by(OPERATOR_LABEL, true), SECOND_OVERLAY_LABEL);
        assert!(!is_overlay(OPERATOR_LABEL));
    }
}
