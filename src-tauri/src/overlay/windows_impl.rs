//! The overlay under Windows: shown and raised without taking the keyboard from the slides.

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GWL_STYLE, HWND_TOPMOST, STYLESTRUCT, SW_SHOWNA, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER,
    SWP_NOSENDCHANGING, SWP_NOSIZE, SetWindowPos, ShowWindow, WM_STYLECHANGING, WS_VISIBLE,
};

/// Any number: Windows tells subclasses apart by their function as well.
const STAY_VISIBLE: usize = 1;

/// Run `show`, which has tao put a hidden window on the screen, without the window being activated.
/// On the thread that owns the window.
///
/// Tao does that with `SW_SHOW`, which activates a window even with `WS_EX_NOACTIVATE`: the style is
/// about clicks, and about which window comes next when the active one closes. A slide show in full
/// screen then no longer hears its keys or the clicker. So the window is shown here first, by the
/// one call that leaves the keyboard alone, and tao only takes note. It would clear `WS_VISIBLE`
/// on the way, to give its own `SW_SHOW` something to do; `stay_visible` keeps that bit, and
/// `SW_SHOW` does nothing to a window that is visible.
pub(super) fn without_activating(hwnd: HWND, show: impl FnOnce()) {
    // SAFETY: `hwnd` is a live handle to a window of this process, made by this thread, as
    // `SetWindowSubclass` requires. `stay_visible` is a function of the program and holds no
    // data, and it is taken off again below.
    unsafe {
        if SetWindowSubclass(hwnd, Some(stay_visible), STAY_VISIBLE, 0) != 0 {
            ShowWindow(hwnd, SW_SHOWNA);
        }
    }
    show();
    // SAFETY: as above. Taking off what could not be put on does nothing.
    unsafe {
        RemoveWindowSubclass(hwnd, Some(stay_visible), STAY_VISIBLE);
    }
}

/// Answers a change of the window's styles by keeping it visible.
unsafe extern "system" fn stay_visible(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    // `GWL_STYLE` or `GWL_EXSTYLE`: two small negative numbers.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        reason = "an `int` that Windows widened"
    )]
    let which = wparam as i32;
    // SAFETY: with this message `lparam` points to a `STYLESTRUCT` that is there to be changed
    // while the message is answered. Everything else goes on as Windows sent it.
    unsafe {
        if message == WM_STYLECHANGING && which == GWL_STYLE {
            (*(lparam as *mut STYLESTRUCT)).styleNew |= WS_VISIBLE;
        }
        DefSubclassProc(hwnd, message, wparam, lparam)
    }
}

/// Raise a window to the top of the always-on-top band without activating it.
pub(super) fn raise(hwnd: HWND) {
    // SAFETY: `hwnd` is a live handle to a window owned by this process. The call only reorders
    // it (NOMOVE | NOSIZE) and never activates it (NOACTIVATE), so it cannot steal focus from
    // the slides.
    unsafe {
        SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_NOSENDCHANGING,
        );
    }
}

#[cfg(test)]
mod tests {
    use std::ptr::{null, null_mut};

    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::SetActiveWindow;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, GUITHREADINFO, GetGUIThreadInfo, GetWindowLongW,
        IsWindowVisible, SW_HIDE, SW_SHOW, SWP_FRAMECHANGED, SWP_NOZORDER, SetWindowLongW,
        WS_EX_NOACTIVATE, WS_POPUP,
    };

    use super::*;

    /// A hidden window of this thread.
    fn window(extended: u32) -> HWND {
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        // SAFETY: a plain window of a class every process has, with no parent and no data.
        let hwnd = unsafe {
            CreateWindowExW(
                extended,
                class.as_ptr(),
                class.as_ptr(),
                WS_POPUP,
                0,
                0,
                200,
                100,
                null_mut(),
                null_mut(),
                null_mut(),
                null(),
            )
        };
        assert!(!hwnd.is_null());
        hwnd
    }

    /// The window of this thread that has the keyboard.
    fn active() -> HWND {
        // SAFETY: a plain structure of numbers and handles, for which zeros are valid.
        let mut info: GUITHREADINFO = unsafe { std::mem::zeroed() };
        info.cbSize = u32::try_from(size_of::<GUITHREADINFO>()).unwrap();
        // SAFETY: `info` has the size it says.
        assert_ne!(
            unsafe { GetGUIThreadInfo(GetCurrentThreadId(), &raw mut info) },
            0
        );
        info.hwndActive
    }

    /// What tao 0.38 does to show a hidden window (`WindowState::apply_diff`).
    fn as_tao_does(hwnd: HWND) {
        // SAFETY: calls on a live window of this thread.
        unsafe {
            let visible = WS_VISIBLE.cast_signed();
            SetWindowLongW(hwnd, GWL_STYLE, GetWindowLongW(hwnd, GWL_STYLE) & !visible);
            SetWindowPos(
                hwnd,
                null_mut(),
                0,
                0,
                0,
                0,
                SWP_NOZORDER | SWP_NOMOVE | SWP_NOSIZE | SWP_FRAMECHANGED | SWP_NOACTIVATE,
            );
            ShowWindow(hwnd, SW_SHOW);
        }
    }

    fn on_screen(hwnd: HWND) -> bool {
        // SAFETY: a question about a live window.
        unsafe { IsWindowVisible(hwnd) != 0 }
    }

    #[test]
    fn showing_the_overlay_leaves_the_slides_the_keyboard() {
        let (slides, overlay) = (window(0), window(WS_EX_NOACTIVATE));
        // SAFETY: calls on live windows of this thread, here and below. Which window Windows picks
        // when the active one is hidden is its own affair, so the slides are put in front again.
        unsafe { ShowWindow(slides, SW_SHOW) };
        as_tao_does(overlay);
        unsafe {
            ShowWindow(overlay, SW_HIDE);
            SetActiveWindow(slides);
        }
        let before = active();

        let mut shown_first = false;
        without_activating(overlay, || {
            shown_first = on_screen(overlay);
            as_tao_does(overlay);
        });
        let (stays, after) = (on_screen(overlay), active());
        unsafe {
            DestroyWindow(overlay);
            DestroyWindow(slides);
        }

        assert_eq!(before, slides, "the slides have the keyboard to begin with");
        assert!(shown_first, "it is on the screen before tao is told");
        assert!(stays, "and still there afterwards");
        assert_eq!(
            after, slides,
            "the slides keep it, not the overlay ({overlay:?})"
        );
    }
}
