//! The voluntary-support link (issue #180): Buy Me a Coffee, opened in the default browser.
//!
//! The command takes no argument on purpose. Opening a URL the webview chose would hand the
//! interface a way to launch anything the shell can open; this opens one fixed page and
//! nothing else. A plain `target="_blank"` link is not enough either: with no new-window
//! handler, WebView2 opens it in a popup of its own rather than in the operator's browser.

use crate::errors::{AppError, id};

/// The creator's page. Also in `src/lib/support.ts`, which shows it and opens it in a browser
/// preview, in the README and in `.github/FUNDING.yml`; a test below keeps the first in step.
pub const SUPPORT_URL: &str = "https://buymeacoffee.com/fmadore";

#[tauri::command]
pub async fn open_support_page() -> Result<(), AppError> {
    if app_store_build() {
        return Err(AppError::with(
            id::OPEN_LINK,
            "the support page is not offered in the Mac App Store build",
        ));
    }
    tauri::async_runtime::spawn_blocking(|| open(SUPPORT_URL))
        .await
        .map_err(|e| AppError::with(id::TASK_FAILED, e))?
}

/// Whether the interface may show the support link. Not in the Mac App Store build: App Review
/// Guideline 3.1.1 allows tips there only through in-app purchase, and the store build is free
/// with nothing to buy, as Kalamu's is. The Microsoft Store and the direct downloads keep it.
#[tauri::command]
pub fn support_link_allowed() -> bool {
    !app_store_build()
}

/// Whether this is the Mac App Store build. It is the only sandboxed one, and macOS sets
/// `APP_SANDBOX_CONTAINER_ID` in a sandboxed app's environment.
pub(crate) fn app_store_build() -> bool {
    cfg!(target_os = "macos") && std::env::var_os("APP_SANDBOX_CONTAINER_ID").is_some()
}

/// Open one of the app's own fixed pages in the default browser: this one, or the Zoom setup
/// guide (`zoom::GUIDE_URL`). Never a URL the interface chose.
#[cfg(windows)]
pub(crate) fn open(url: &str) -> Result<(), AppError> {
    use std::ptr::{null, null_mut};
    use windows_sys::Win32::System::Com::{
        COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize,
    };
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let verb: Vec<u16> = "open".encode_utf16().chain([0]).collect();
    let file: Vec<u16> = url.encode_utf16().chain([0]).collect();

    // SAFETY: both strings are NUL-terminated UTF-16 buffers that outlive the call, and the
    // null owner window, parameters and directory are documented as allowed. COM is set up
    // first because ShellExecute may hand the URL to a shell extension that needs it; the
    // blocking-pool thread is ours for the duration, and an `S_FALSE` (already initialised)
    // still has to be balanced, so any non-failure result is uninitialised again.
    let result = unsafe {
        let com = CoInitializeEx(
            null(),
            (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE).cast_unsigned(),
        );
        let instance = ShellExecuteW(
            null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        );
        if com >= 0 {
            CoUninitialize();
        }
        instance.addr()
    };

    // Anything above 32 is success; the documented failures are the small values below it.
    if result > 32 {
        Ok(())
    } else {
        Err(AppError::with(
            id::OPEN_LINK,
            format!("ShellExecute returned {result}"),
        ))
    }
}

/// macOS: `NSWorkspace` hands the page to the default browser. Public AppKit, allowed in the
/// App Sandbox, and no process is started.
#[cfg(target_os = "macos")]
pub(crate) fn open(url: &str) -> Result<(), AppError> {
    use objc2_app_kit::NSWorkspace;
    use objc2_foundation::{NSString, NSURL};

    let Some(address) = NSURL::URLWithString(&NSString::from_str(url)) else {
        return Err(AppError::with(id::OPEN_LINK, "not a valid address"));
    };
    if NSWorkspace::sharedWorkspace().openURL(&address) {
        Ok(())
    } else {
        Err(AppError::with(
            id::OPEN_LINK,
            "NSWorkspace could not open the page",
        ))
    }
}

/// Linux: `xdg-open`, which every desktop provides, hands the page to the default browser. Its
/// exit is awaited on a thread of its own, so a browser it happens to run in the foreground
/// never holds this one; only a failure to start it is reported.
#[cfg(target_os = "linux")]
pub(crate) fn open(url: &str) -> Result<(), AppError> {
    use std::process::{Command, Stdio};

    let mut child = Command::new("xdg-open")
        .arg(url)
        // Set for this app's own WebKit (`lib.rs`), not for a browser that happens to use it.
        .env_remove(crate::WEBKIT_COMPOSITING_VAR)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| AppError::with(id::OPEN_LINK, format!("xdg-open could not start: {e}")))?;
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
pub(crate) fn open(_url: &str) -> Result<(), AppError> {
    Err(AppError::with(
        id::OPEN_LINK,
        "opening a browser is only implemented on Windows, macOS and Linux",
    ))
}

#[cfg(test)]
mod tests {
    use super::SUPPORT_URL;

    const FRONT_END: &str = include_str!("../../src/lib/support.ts");

    #[test]
    fn the_page_is_https() {
        assert!(SUPPORT_URL.starts_with("https://"));
    }

    #[test]
    fn the_front_end_names_the_same_page() {
        assert!(
            FRONT_END.contains(&format!("'{SUPPORT_URL}'")),
            "src/lib/support.ts shows a different support page from the one this opens"
        );
    }
}
