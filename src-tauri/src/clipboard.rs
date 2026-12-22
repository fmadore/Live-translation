//! Plain-text clipboard writes for dictation (`write_clipboard`).
//!
//! Writing from the Rust core instead of the webview's `navigator.clipboard.writeText` works
//! even when the operator window is unfocused or hidden — for instance when the operator
//! clicks Stop and immediately switches to the application they are about to paste into while
//! Whisper or a cloud stream finishes draining its last words.
//!
//! Uses `arboard` with default features disabled (text only, no image pipeline): Win32
//! `SetClipboardData` on Windows (MSIX-safe), AppKit `NSPasteboard` on macOS (App Sandbox
//! safe, no entitlements), and X11 / Wayland data-control on Linux. Never simulates keystrokes
//! or requests Accessibility permissions.

use tauri::State;

use crate::errors::{AppError, id};

/// Managed clipboard state. On Linux X11, the process that wrote the clipboard must keep its
/// `arboard::Clipboard` handle alive to answer paste requests from other apps; keeping one
/// handle here preserves the text until the next copy; `release` hands it to the desktop's
/// clipboard manager on the way out. On Windows and macOS the OS
/// owns the clipboard contents once set, and macOS's `NSPasteboard` handle is `!Send`, so
/// those platforms open a fresh handle per write on the main thread.
#[derive(Default)]
pub struct ClipboardState {
    #[cfg(target_os = "linux")]
    inner: std::sync::Mutex<Option<arboard::Clipboard>>,
}

impl ClipboardState {
    /// Let go of the clipboard as the app ends. Dropping the last handle is what makes `arboard`
    /// hand the text to the clipboard manager, and managed state is never dropped: tao ends the
    /// process from inside the event loop. Without this, text dictated just before quitting
    /// could no longer be pasted on X11.
    pub fn release(&self) {
        #[cfg(target_os = "linux")]
        drop(crate::sync::lock(&self.inner).take());
    }
}

trait ClipboardSink {
    fn set_text(&self, text: &str) -> Result<(), String>;
}

struct OsClipboard<'a> {
    #[cfg(target_os = "linux")]
    state: &'a ClipboardState,
    #[cfg(not(target_os = "linux"))]
    _marker: std::marker::PhantomData<&'a ()>,
}

impl ClipboardSink for OsClipboard<'_> {
    #[cfg(target_os = "linux")]
    fn set_text(&self, text: &str) -> Result<(), String> {
        let mut guard = crate::sync::lock(&self.state.inner);
        if guard.is_none() {
            *guard = Some(arboard::Clipboard::new().map_err(|e| e.to_string())?);
        }
        let result = guard
            .as_mut()
            .expect("clipboard initialized above")
            .set_text(text.to_owned());
        if result.is_err() {
            // Re-open on the next write if the X11/Wayland connection dropped.
            *guard = None;
        }
        result.map_err(|e| e.to_string())
    }

    #[cfg(not(target_os = "linux"))]
    fn set_text(&self, text: &str) -> Result<(), String> {
        let mut clipboard = arboard::Clipboard::new().map_err(|e| e.to_string())?;
        clipboard
            .set_text(text.to_owned())
            .map_err(|e| e.to_string())
    }
}

fn write_with(sink: &impl ClipboardSink, text: &str) -> Result<(), AppError> {
    sink.set_text(text)
        .map_err(|error| AppError::with(id::CLIPBOARD_WRITE, error))
}

/// Write plain UTF-8 text to the system clipboard. Operator window only.
///
/// Synchronous on purpose: Tauri runs sync commands on the main thread, where macOS AppKit
/// (`NSPasteboard`) expects to be called, and setting text is non-blocking.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri commands receive their arguments by value"
)]
pub fn write_clipboard(state: State<'_, ClipboardState>, text: String) -> Result<(), AppError> {
    #[cfg(target_os = "linux")]
    let sink = OsClipboard { state: &state };
    #[cfg(not(target_os = "linux"))]
    let sink = {
        let _ = &state;
        OsClipboard {
            _marker: std::marker::PhantomData,
        }
    };
    write_with(&sink, &text)
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    #[derive(Default)]
    struct FakeClipboard {
        written: RefCell<Vec<String>>,
        fail: Option<&'static str>,
    }

    impl ClipboardSink for FakeClipboard {
        fn set_text(&self, text: &str) -> Result<(), String> {
            if let Some(reason) = self.fail {
                return Err(reason.into());
            }
            self.written.borrow_mut().push(text.to_owned());
            Ok(())
        }
    }

    #[test]
    fn writes_text_as_given() {
        let sink = FakeClipboard::default();
        write_with(&sink, "Bonjour le monde.").unwrap();
        assert_eq!(*sink.written.borrow(), ["Bonjour le monde."]);
    }

    /// The handle has to be dropped for `arboard` to hand the text over. Needs a display, so it
    /// is skipped where there is none.
    #[cfg(target_os = "linux")]
    #[test]
    fn leaving_lets_go_of_the_clipboard() {
        let state = ClipboardState::default();
        // Nothing was ever copied: nothing to do.
        state.release();
        let sink = OsClipboard { state: &state };
        if let Err(reason) = sink.set_text("Bonjour") {
            eprintln!("no clipboard to write to ({reason}); skipping");
            return;
        }
        assert!(crate::sync::lock(&state.inner).is_some());
        state.release();
        assert!(crate::sync::lock(&state.inner).is_none());
    }

    #[test]
    fn maps_clipboard_failures_to_structured_error() {
        let sink = FakeClipboard {
            fail: Some("clipboard locked by another process"),
            ..FakeClipboard::default()
        };
        let error = write_with(&sink, "hello").unwrap_err();
        assert_eq!(error.id, id::CLIPBOARD_WRITE);
        assert_eq!(
            error.detail.as_deref(),
            Some("clipboard locked by another process")
        );
    }
}
