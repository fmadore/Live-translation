//! The pages the app opens outside itself: in the default browser, or in the system's settings.
//!
//! The interface names one, and the address is looked up here. Taking an address from it would
//! hand the webview a way to launch anything the shell can open. A plain `target="_blank"`
//! link is no alternative: Tauri refuses a new window that nothing in the app asks for, so such
//! a link does nothing at all.

use serde::Deserialize;

use crate::blocking;
use crate::errors::{AppError, id};
use crate::support::app_store_build;
use crate::types::Provider;

/// A page of the app's own choosing, as the interface names it. `src/lib/pages.svelte.ts` has
/// the same names and addresses, to show on hover and to open in a browser preview;
/// `contract.test.ts` keeps the two in step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum AppPage {
    /// Voluntary support (issue #180). Also in the README and in `.github/FUNDING.yml`.
    Support,
    /// The step-by-step guide to captions in Zoom: Zoom's settings are several menus deep, and
    /// the host's part happens outside this app.
    ZoomGuide,
    PrivacyPolicy,
    /// Where the provider's API keys are made.
    ApiKeys(Provider),
    /// Where the provider says what it charges today.
    Prices(Provider),
    /// Where the system's settings put a failed capture right.
    SystemSettings(SettingsPage),
}

/// A page of the system's own settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SettingsPage {
    /// The devices, and which of them are the defaults.
    Sound,
    /// Which apps may use the microphone.
    Microphone,
    /// Which apps may record what the computer plays: a permission on macOS alone.
    SystemAudio,
}

impl AppPage {
    fn address(self) -> Option<&'static str> {
        match self {
            AppPage::Support => Some("https://buymeacoffee.com/fmadore"),
            AppPage::ZoomGuide => {
                Some("https://live-translation.frederickmadore.com/zoom-captions.html")
            }
            AppPage::PrivacyPolicy => {
                Some("https://live-translation.frederickmadore.com/privacy.html")
            }
            AppPage::ApiKeys(provider) => key_page(provider),
            AppPage::Prices(provider) => price_page(provider),
            AppPage::SystemSettings(page) => settings_page(page),
        }
    }
}

/// `page` as Windows Settings is asked for it.
#[cfg(windows)]
#[expect(clippy::unnecessary_wraps, reason = "Linux has no such address")]
fn settings_page(page: SettingsPage) -> Option<&'static str> {
    Some(match page {
        SettingsPage::Sound | SettingsPage::SystemAudio => "ms-settings:sound",
        SettingsPage::Microphone => "ms-settings:privacy-microphone",
    })
}

/// `page` as System Settings is asked for it. Apple does not document these addresses; one it
/// no longer knows opens System Settings where it was last left.
#[cfg(target_os = "macos")]
#[expect(clippy::unnecessary_wraps, reason = "Linux has no such address")]
fn settings_page(page: SettingsPage) -> Option<&'static str> {
    Some(match page {
        SettingsPage::Sound => "x-apple.systempreferences:com.apple.preference.sound",
        SettingsPage::Microphone => {
            "x-apple.systempreferences:com.apple.preference.security?Privacy_Microphone"
        }
        SettingsPage::SystemAudio => {
            "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture"
        }
    })
}

/// Each Linux desktop has a settings app of its own and no address in common, so the interface
/// offers none there (`platform.ts`).
#[cfg(target_os = "linux")]
fn settings_page(_page: SettingsPage) -> Option<&'static str> {
    None
}

/// Where `provider`'s API keys are made; `None` for an engine that needs none.
fn key_page(provider: Provider) -> Option<&'static str> {
    // Listed rather than `_`, so a new provider has to state its page.
    match provider {
        Provider::Gemini | Provider::GeminiTranscribe => {
            Some("https://aistudio.google.com/api-keys")
        }
        Provider::OpenAi | Provider::OpenAiTranscribe => {
            Some("https://platform.openai.com/api-keys")
        }
        Provider::Mistral => Some("https://console.mistral.ai/api-keys"),
        Provider::DeepL => Some("https://www.deepl.com/your-account/keys"),
        Provider::Qwen => {
            Some("https://modelstudio.console.alibabacloud.com/ap-southeast-1/?tab=model#/api-key")
        }
        Provider::OnDevice | Provider::Whisper | Provider::WhisperTranslate => None,
    }
}

/// Where `provider` publishes the rate the app shows for it; `None` for an engine that costs
/// nothing, and for DeepL, which does not publish the rate of its Voice API.
fn price_page(provider: Provider) -> Option<&'static str> {
    match provider {
        Provider::Gemini | Provider::GeminiTranscribe => {
            Some("https://aistudio.google.com/docs/pricing")
        }
        Provider::OpenAi | Provider::OpenAiTranscribe => {
            Some("https://developers.openai.com/api/docs/pricing")
        }
        Provider::Mistral => {
            Some("https://docs.mistral.ai/models/voxtral-mini-transcribe-realtime-3-1")
        }
        Provider::Qwen => Some("https://www.alibabacloud.com/help/en/model-studio/model-pricing"),
        Provider::DeepL | Provider::OnDevice | Provider::Whisper | Provider::WhisperTranslate => {
            None
        }
    }
}

/// Open `page` in the default browser, or the system's settings at it.
#[tauri::command]
pub async fn open_page(page: AppPage) -> Result<(), AppError> {
    if page == AppPage::Support && app_store_build() {
        return Err(AppError::with(
            id::OPEN_LINK,
            "the support page is not offered in the Mac App Store build",
        ));
    }
    let Some(address) = page.address() else {
        return Err(AppError::with(id::OPEN_LINK, "there is no such page here"));
    };
    blocking::run(move || open(address)).await?
}

/// Open an address the core chose: one of the pages above, or the release page `update.rs`
/// builds. Never one from the interface.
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

#[cfg(test)]
mod tests {
    use super::{AppPage, SettingsPage, key_page, price_page};
    use crate::types::Provider;

    #[test]
    fn a_page_is_named_as_the_interface_writes_it() {
        let named = |json: &str| serde_json::from_str::<AppPage>(json).unwrap();
        assert_eq!(named(r#""support""#), AppPage::Support);
        assert_eq!(named(r#""zoomGuide""#), AppPage::ZoomGuide);
        assert_eq!(
            named(r#"{"apiKeys":"openai-transcribe"}"#),
            AppPage::ApiKeys(Provider::OpenAiTranscribe)
        );
        assert_eq!(
            named(r#"{"prices":"mistral"}"#),
            AppPage::Prices(Provider::Mistral)
        );
        assert_eq!(
            named(r#"{"systemSettings":"systemAudio"}"#),
            AppPage::SystemSettings(SettingsPage::SystemAudio)
        );
        // An address is not a name, whatever it is.
        assert!(serde_json::from_str::<AppPage>(r#""https://example.org""#).is_err());
    }

    #[test]
    fn every_engine_that_needs_a_key_has_a_page_for_it() {
        for provider in [
            Provider::Gemini,
            Provider::GeminiTranscribe,
            Provider::OpenAi,
            Provider::OpenAiTranscribe,
            Provider::Mistral,
            Provider::DeepL,
            Provider::Qwen,
            Provider::OnDevice,
            Provider::Whisper,
            Provider::WhisperTranslate,
        ] {
            let page = key_page(provider);
            assert_eq!(page.is_some(), provider.requires_api_key(), "{provider:?}");
            for page in [page, price_page(provider)].into_iter().flatten() {
                assert!(page.starts_with("https://"), "{provider:?}");
            }
        }
        for page in [AppPage::Support, AppPage::ZoomGuide, AppPage::PrivacyPolicy] {
            assert!(page.address().unwrap().starts_with("https://"), "{page:?}");
        }
    }

    #[test]
    fn the_systems_settings_open_at_the_page_that_is_named() {
        for page in [
            SettingsPage::Sound,
            SettingsPage::Microphone,
            SettingsPage::SystemAudio,
        ] {
            let address = AppPage::SystemSettings(page).address();
            // Windows, macOS, and Linux, where there is nothing to name.
            let scheme = if cfg!(windows) {
                Some("ms-settings:")
            } else if cfg!(target_os = "macos") {
                Some("x-apple.systempreferences:")
            } else {
                None
            };
            assert_eq!(address.is_some(), scheme.is_some(), "{page:?}");
            if let (Some(address), Some(scheme)) = (address, scheme) {
                assert!(address.starts_with(scheme), "{page:?}: {address}");
            }
        }
    }
}
