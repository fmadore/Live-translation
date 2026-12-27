//! Tauri commands exposed to the front-end. Thin wrappers over `secrets`, `audio`, and the
//! `SessionManager`. Errors are surfaced to JS as an `AppError` — an id the interface
//! translates plus the untranslated technical detail; see `errors.rs`.
//!
//! Most commands are `async`, and hand blocking keychain, device, filesystem and thread-join
//! work to Tauri's blocking pool. Five are synchronous, so Tauri runs them on the main thread:
//! `whisper_cpu_support`, `pause_session`, `cancel_whisper_download`, `discard_whisper_pending`
//! and `stop_whisper_test`. Each only reads an answer worked out once or signals something
//! already running, which is quicker than handing it to a worker would be.

use tauri::{AppHandle, Emitter, Manager, State};

use crate::audio::list_input_devices;
use crate::audio::recording::{self, ChosenRecording};
use crate::blocking;
use crate::deepl;
use crate::errors::{AppError, id};
use crate::ondevice::{self, OnDeviceReadiness};
use crate::overlay::{self, OVERLAY_LABEL};
use crate::placement::second::SecondOverlay;
use crate::secrets;
use crate::session::{SessionManager, capture_lost, deepl_api_base};
use crate::textscale;
use crate::types::{
    AudioDevice, AudioSource, CurrentRun, DeepLVocabulary, OfRun, Provider, Recording,
    SourceSwitch, StartOptions, events,
};

#[tauri::command]
pub async fn list_microphones() -> Result<Vec<AudioDevice>, AppError> {
    blocking::run_as(id::DEVICE_ENUMERATION, list_input_devices).await
}

#[tauri::command]
pub async fn list_outputs() -> Result<Vec<AudioDevice>, AppError> {
    blocking::run_as(id::DEVICE_ENUMERATION, crate::audio::devices::list_outputs).await
}

#[tauri::command]
pub async fn has_api_key(provider: Provider) -> Result<bool, AppError> {
    blocking::run_as(id::KEYCHAIN, move || secrets::has_api_key(provider)).await
}

/// The glossaries and spoken terms in the operator's DeepL account, for the setup to offer.
#[tauri::command]
pub async fn deepl_vocabulary() -> Result<DeepLVocabulary, AppError> {
    let key = blocking::run_as(id::KEYCHAIN, || {
        secrets::has_api_key(Provider::DeepL)?
            .then(|| secrets::resolve_api_key(Provider::DeepL))
            .transpose()
    })
    .await?
    .ok_or_else(|| AppError::complete(id::DEEPL_NO_KEY))?;
    secrets::check_plan(Provider::DeepL, &key).map_err(|_| paid_plan_required())?;
    deepl::vocabulary(&deepl_api_base(), &key)
        .await
        .map_err(|error| AppError::with(id::DEEPL_VOCABULARY, error))
}

#[tauri::command]
pub async fn list_applications() -> Result<crate::audio::applications::ApplicationList, AppError> {
    blocking::run_as(id::DEVICE_ENUMERATION, crate::audio::applications::list).await
}

#[tauri::command]
pub async fn set_api_key(provider: Provider, key: String) -> Result<(), AppError> {
    blocking::run_or(id::KEYCHAIN, move || secrets::set_api_key(provider, &key))
        .await?
        .map_err(|error| key_error(&error))
}

/// A key refused for its format never reached Credential Manager, so it gets its own sentence:
/// "Windows Credential Manager refused the request" would send the operator looking in the
/// wrong place.
fn key_error(error: &anyhow::Error) -> AppError {
    if let Some(format) = error.downcast_ref::<secrets::KeyFormat>() {
        return AppError::with(id::API_KEY_FORMAT, format);
    }
    if error.downcast_ref::<secrets::FreePlanKey>().is_some() {
        return paid_plan_required();
    }
    AppError::with(id::KEYCHAIN, error)
}

#[tauri::command]
pub async fn clear_api_key(provider: Provider) -> Result<(), AppError> {
    blocking::run_as(id::KEYCHAIN, move || secrets::clear_api_key(provider)).await
}

#[tauri::command]
pub async fn ondevice_readiness(app: AppHandle) -> Result<OnDeviceReadiness, AppError> {
    blocking::run_or(id::DEMO_UNAVAILABLE, move || ondevice::readiness(&app)).await
}

/// Ask for a recording to caption, and look into it. The window learns its name and its length,
/// and gives them back to `start_session`; where the file is stays here. `None` when the dialog is
/// cancelled. `kind` says what the dialog lists.
#[tauri::command]
pub async fn choose_recording(
    window: tauri::WebviewWindow,
    chosen: State<'_, ChosenRecording>,
    kind: String,
) -> Result<Option<Recording>, AppError> {
    let file = blocking::run(move || recording::choose(window, kind)).await??;
    Ok(file.map(|file| chosen.set(file)))
}

#[tauri::command]
pub async fn start_session(
    app: AppHandle,
    manager: State<'_, SessionManager>,
    options: StartOptions,
) -> Result<u64, AppError> {
    // Checked before anything is stopped or opened, and given its own sentence: "the session
    // could not be started" would not tell the operator that no retry can help on this PC.
    if options.provider.is_local_whisper() {
        crate::whisper::cpu::ensure_supported()
            .map_err(|error| AppError::with(id::WHISPER_CPU, error))?;
    }
    manager
        .start(&app, options)
        .await
        .map_err(|error| start_error(&error))
}

/// A DeepL Free key: the catalogue's sentence says all there is to say.
fn paid_plan_required() -> AppError {
    AppError::complete(id::DEEPL_PAID_PLAN)
}

/// The failures at Start that need the operator to change something get a sentence of their
/// own: "the session could not be started" would not say that this PC, or this key's plan, can
/// never run it, nor that the application to caption has closed.
fn start_error(error: &anyhow::Error) -> AppError {
    if let Some(unsupported) = error.downcast_ref::<crate::whisper::cpu::Unsupported>() {
        return AppError::with(id::WHISPER_CPU, unsupported);
    }
    if error.downcast_ref::<secrets::FreePlanKey>().is_some() {
        return paid_plan_required();
    }
    capture_lost(error).unwrap_or_else(|| AppError::with(id::SESSION_START, error))
}

/// Likewise for the audio test.
fn audio_test_error(error: &anyhow::Error) -> AppError {
    capture_lost(error).unwrap_or_else(|| AppError::with(id::AUDIO_TEST_START, error))
}

/// Continue one source of the running session with offline Whisper, from the operator's
/// fallback banner; see `SessionManager::switch_source`. The operator window's alone: the
/// overlay is never granted it.
#[tauri::command]
pub async fn switch_source_engine(
    app: AppHandle,
    manager: State<'_, SessionManager>,
    request: SourceSwitch,
) -> Result<(), AppError> {
    manager
        .switch_source(&app, request)
        .await
        .map_err(|error| crate::session::switch_error(&error))
}

/// Whether this processor can run local Whisper, asked once by the setup sheet so an
/// unsupported PC is told before Start rather than by it.
#[tauri::command]
pub fn whisper_cpu_support() -> crate::whisper::cpu::CpuSupport {
    crate::whisper::cpu::support().clone()
}

/// Pause or resume the running session; see `SessionManager::set_paused`.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri commands receive their arguments by value"
)]
pub fn pause_session(
    app: AppHandle,
    manager: State<'_, SessionManager>,
    paused: bool,
) -> Result<(), AppError> {
    manager
        .set_paused(&app, paused)
        .map_err(|error| AppError::with(id::SESSION_PAUSE, &error))
}

#[tauri::command]
pub async fn whisper_models(
    app: AppHandle,
) -> Result<Vec<crate::whisper::models::ModelInfo>, AppError> {
    blocking::run_as(id::WHISPER_MODEL, move || {
        let dir = crate::whisper::models::directory(&app)?;
        Ok::<_, anyhow::Error>(
            app.state::<crate::whisper::models::ModelManager>()
                .list(&dir),
        )
    })
    .await
}

/// Failures keep reqwest's whole cause chain (B7): behind a proxy, "error sending request"
/// alone cannot tell a refused tunnel from a certificate the proxy substituted.
#[tauri::command]
pub async fn download_whisper_model(
    app: AppHandle,
    model: crate::whisper::models::ModelId,
) -> Result<(), AppError> {
    let manager = app
        .state::<crate::whisper::models::ModelManager>()
        .inner()
        .clone();
    let cache = app.state::<crate::whisper::ModelCache>().inner().clone();
    let dir = blocking::run_as(id::WHISPER_MODEL, move || {
        crate::whisper::models::directory(&app)
    })
    .await?;
    let evict = move || cache.evict(model);
    manager.download(&dir, model, evict).await.map_err(|e| {
        if e.downcast_ref::<crate::whisper::models::NoSpace>()
            .is_some()
        {
            AppError::with(id::WHISPER_NO_SPACE, e)
        } else {
            AppError::with(id::WHISPER_MODEL, e)
        }
    })
}

#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri commands receive their arguments by value"
)]
pub fn cancel_whisper_download(manager: State<'_, crate::whisper::models::ModelManager>) {
    manager.cancel_download();
}

#[tauri::command]
pub async fn remove_whisper_model(
    app: AppHandle,
    model: crate::whisper::models::ModelId,
) -> Result<(), AppError> {
    blocking::run_as(id::WHISPER_MODEL, move || {
        let dir = crate::whisper::models::directory(&app)?;
        app.state::<crate::whisper::models::ModelManager>()
            .remove(&dir, model, || {
                app.state::<crate::whisper::ModelCache>().evict(model);
            })
    })
    .await
}

#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri commands receive their arguments by value"
)]
pub fn discard_whisper_pending(manager: State<'_, SessionManager>) {
    manager.discard_local_pending();
}

/// Time a model that is downloaded on a recording that the app brings (`whisper/speed.rs`), so that
/// the operator can choose one that keeps up on this computer. Nothing when it was ended before it
/// was done, by Start, Quit or `stop_whisper_test`.
#[tauri::command]
pub async fn test_whisper_model(
    app: AppHandle,
    manager: State<'_, SessionManager>,
    model: crate::whisper::models::ModelId,
    graphics: bool,
    detecting: bool,
    threads: Option<std::num::NonZeroU8>,
) -> Result<Option<crate::whisper::speed::Speed>, AppError> {
    crate::whisper::cpu::ensure_supported()
        .map_err(|error| AppError::with(id::WHISPER_CPU, error))?;
    let setup = crate::whisper::speed::Setup {
        graphics,
        detecting,
        threads: threads.map(|n| n.get().into()),
    };
    manager
        .test_model(&app, model, setup)
        .await
        .map_err(|error| AppError::with(id::WHISPER_TEST, error))
}

/// End the test of a model, and nothing else: a session that has just taken its place goes on.
#[tauri::command]
#[expect(
    clippy::needless_pass_by_value,
    reason = "Tauri commands receive their arguments by value"
)]
pub fn stop_whisper_test(manager: State<'_, SessionManager>) {
    manager.end_model_test();
}

#[tauri::command]
pub async fn stop_session(
    app: AppHandle,
    manager: State<'_, SessionManager>,
) -> Result<Option<u64>, AppError> {
    Ok(manager.stop(&app).await)
}

/// The run going on, or nothing, for an operator window that was reloaded during it. The operator
/// window's alone: it answers with the setup, and the overlay has no use for a run.
#[tauri::command]
pub async fn current_run(
    manager: State<'_, SessionManager>,
) -> Result<Option<OfRun<CurrentRun>>, AppError> {
    Ok(manager.current_run().await)
}

/// Start level-only capture from the preflight so the operator can confirm a source is
/// actually producing sound. Opens no provider connection and keeps no audio; see
/// `SessionManager::start_test`.
#[tauri::command]
pub async fn start_audio_test(
    app: AppHandle,
    manager: State<'_, SessionManager>,
    source: AudioSource,
    mic_device: Option<String>,
    system_device_id: Option<String>,
    system_capture: Option<crate::audio::applications::SystemCapture>,
) -> Result<(), AppError> {
    manager
        .start_test(
            &app,
            source,
            mic_device,
            system_device_id,
            system_capture.unwrap_or_default(),
        )
        .await
        .map_err(|error| audio_test_error(&error))
}

#[tauri::command]
pub async fn stop_audio_test(
    app: AppHandle,
    manager: State<'_, SessionManager>,
) -> Result<(), AppError> {
    manager.stop_test(&app).await;
    Ok(())
}

/// Toggle click-through on the caption overlay. Enabled while captioning so the overlay
/// never steals clicks from the slides; disabled by "Move overlay" in the operator window
/// so the overlay can be dragged and resized into place. The overlay itself may only restore
/// click-through (`enabled == true`), enforcing the boundary documented in `capabilities/overlay.json`.
/// `second`: which overlay the operator window means. An overlay means itself.
#[tauri::command]
pub async fn set_overlay_click_through(
    window: tauri::WebviewWindow,
    enabled: bool,
    second: Option<bool>,
) -> Result<(), AppError> {
    if !enabled && overlay::is_overlay(window.label()) {
        return Err(AppError::with(
            id::OVERLAY_WINDOW,
            "The caption overlay may only restore click-through",
        ));
    }
    let win = overlay::meant(&window, second)?;
    win.set_ignore_cursor_events(enabled)
        .map_err(|error| AppError::with(id::OVERLAY_WINDOW, error))?;
    // Click-through and no-activate go together: while captioning the overlay must never
    // take focus, but in move mode it has to in order to be dragged.
    overlay::set_no_activate(&win, enabled);
    Ok(())
}

/// The overlay's side of the conversation with the operator window: sent on as
/// `events::OVERLAY_STATE`, with which overlay it is. Overlay-only. It replaces the overlay's own
/// `emit`, which could send any event under any name; see `overlay::OverlayState`.
#[tauri::command]
pub async fn report_overlay_state(
    window: tauri::WebviewWindow,
    state: overlay::OverlayState,
) -> Result<(), AppError> {
    let window = overlay::itself(window)?;
    let state = state.said_by(window.label());
    // Broadcast, like every other core event; see the comment in `lib.rs`.
    window
        .emit(events::OVERLAY_STATE, state)
        .map_err(|error| AppError::with(id::OVERLAY_WINDOW, error))
}

/// Start dragging the overlay with the mouse, in move mode. Overlay-only, in place of the core
/// `start_dragging`, which takes any window's label: the overlay may move itself and nothing
/// else.
#[tauri::command]
pub async fn start_overlay_drag(window: tauri::WebviewWindow) -> Result<(), AppError> {
    overlay::itself(window)?
        .start_dragging()
        .map_err(|error| AppError::with(id::OVERLAY_WINDOW, error))
}

/// Show or hide the captions, on every overlay there is.
#[tauri::command]
pub async fn show_overlay(
    app: AppHandle,
    second: State<'_, SecondOverlay>,
    visible: bool,
) -> Result<(), AppError> {
    if let Some(win) = app.get_webview_window(OVERLAY_LABEL) {
        overlay::show(&win, visible)?;
    }
    second.show(&app, visible).await
}

/// The operator's Windows text-scale factor, asked for once as the window boots.
///
/// A command rather than only an event because the window has to lay itself out before it
/// could possibly have subscribed to anything, and an operator who needs 225% text should
/// never see one frame of 9.5px type. Changes after boot arrive on `events::TEXT_SCALE`.
#[tauri::command]
pub async fn text_scale_factor() -> f64 {
    textscale::current()
}

/// Show Windows Save As, then atomically write only to the selected destination.
#[tauri::command]
pub async fn save_transcript(
    app: AppHandle,
    window: tauri::WebviewWindow,
    content: String,
    filename: String,
) -> Result<Option<String>, AppError> {
    blocking::run(move || crate::export::save(app, window, content, filename)).await?
}

/// Ask for a folder, then write several transcripts into it under names that overwrite
/// nothing. `None` when the dialog is cancelled; files that could not be written are listed.
#[tauri::command]
pub async fn export_transcripts(
    app: AppHandle,
    window: tauri::WebviewWindow,
    files: Vec<crate::export::ExportFile>,
) -> Result<Option<crate::export::BatchExport>, AppError> {
    blocking::run(move || crate::export::save_many(app, window, files)).await?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_malformed_key_gets_its_own_sentence_and_names_the_character() {
        let refused = secrets::set_api_key(Provider::Mistral, "abc\u{200B}def").unwrap_err();
        assert_eq!(
            key_error(&refused),
            AppError::with(id::API_KEY_FORMAT, "character U+200B at position 4")
        );
    }

    /// A DeepL Free key is refused with the plan's sentence, when saved and at Start alike.
    #[test]
    fn a_deepl_free_key_gets_the_paid_plan_sentence() {
        let refused = secrets::set_api_key(Provider::DeepL, "abc-def:fx").unwrap_err();
        assert_eq!(key_error(&refused), paid_plan_required());
        let at_start = anyhow::Error::new(secrets::FreePlanKey).context("session start");
        assert_eq!(start_error(&at_start), paid_plan_required());
        assert_eq!(paid_plan_required().detail, None);
        assert_eq!(
            start_error(&anyhow::anyhow!("no device")).id,
            id::SESSION_START
        );
    }

    /// An application that closed between being chosen and Start used to give a generic
    /// sentence with English detail, though the capture's own failure had the right one.
    #[test]
    fn an_application_that_closed_before_start_gets_its_own_sentence() {
        let closed = anyhow::Error::new(crate::audio::CaptureLost::ApplicationClosed)
            .context("invalid options");
        let expected = AppError::complete(id::APPLICATION_CLOSED);
        assert_eq!(start_error(&closed), expected);
        assert_eq!(audio_test_error(&closed), expected);
        assert_eq!(
            audio_test_error(&anyhow::anyhow!("no device")),
            AppError::with(id::AUDIO_TEST_START, "no device")
        );
    }

    /// Anything else is Credential Manager's, with the Windows error that explains it.
    #[test]
    fn a_keychain_failure_keeps_the_windows_error() {
        let failed = anyhow::anyhow!("Access is denied. (0x80070005)")
            .context("failed to write key to keychain");
        assert_eq!(
            key_error(&failed),
            AppError::with(
                id::KEYCHAIN,
                "failed to write key to keychain: Access is denied. (0x80070005)"
            )
        );
    }
}
