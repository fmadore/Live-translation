//! Live Translation's Whisper on a graphics processor, through Vulkan.
//!
//! The app starts this program beside itself when a local Whisper session begins on Windows or
//! Linux, sends it the model to load, then each window to decode, over standard input and output
//! (`helper_common` has the messages and the loop that answers them). It ends when the app closes
//! its input. Anything that goes wrong here — no Vulkan loader on the PC, so this program cannot
//! even start; no usable graphics processor; the device running out of memory; a driver fault —
//! ends this program, or fails the request, and the app decodes on the processor instead.

mod device;
// Shared word for word with the app (`src/whisper/mod.rs`); some of it is the app's half.
#[allow(dead_code)]
mod engine;

use std::ffi::{CStr, c_char, c_void};
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use helper_common::protocol::{Decode, NO_USABLE_DEVICE, RawSegment};
use helper_common::serve::{self, Engine};
use helper_common::verify;
use whisper_rs::{WhisperContext, WhisperContextParameters, WhisperState};

fn main() -> ExitCode {
    // SAFETY: `log` matches the callback's type, needs no user data and lives as long as the
    // program; nothing else has called whisper.cpp yet.
    unsafe {
        whisper_rs_sys::whisper_log_set(Some(log), std::ptr::null_mut());
        whisper_rs_sys::ggml_log_set(Some(log), std::ptr::null_mut());
    }
    serve::run::<Loaded>("whisper-vulkan")
}

/// whisper.cpp's and ggml's log: their progress is for their developers, but the app reads their
/// warnings and errors from standard error, to say why a load or a window failed.
unsafe extern "C" fn log(
    level: whisper_rs_sys::ggml_log_level,
    text: *const c_char,
    _user: *mut c_void,
) {
    if text.is_null() || !explains(level) {
        return;
    }
    // SAFETY: whisper.cpp and ggml pass a NUL-terminated string, valid for the call.
    let text = unsafe { CStr::from_ptr(text) };
    // Not `eprint!`, which panics if the app has gone, here inside a C call.
    let _ = io::stderr().write_all(text.to_bytes());
}

fn explains(level: whisper_rs_sys::ggml_log_level) -> bool {
    level == whisper_rs_sys::ggml_log_level_GGML_LOG_LEVEL_WARN
        || level == whisper_rs_sys::ggml_log_level_GGML_LOG_LEVEL_ERROR
}

struct Loaded {
    context: WhisperContext,
    state: WhisperState,
    device: String,
}

impl Engine for Loaded {
    fn load(path: &Path, bytes: u64, sha256: &str, allow_software: bool) -> Result<Self, String> {
        load(path, bytes, sha256, allow_software)
    }

    fn device(&self) -> &str {
        &self.device
    }

    fn text_context(&self) -> i32 {
        self.context.n_text_ctx()
    }

    fn tokenize(&self, text: &str) -> Option<Vec<i32>> {
        // Every token stands for at least one byte, so the text's length is room enough:
        // whisper-rs mishandles whisper.cpp's "needs more room" answer.
        self.context.tokenize(text, text.len() + 1).ok()
    }

    fn decode(
        &mut self,
        decode: &Decode,
        samples: &[f32],
    ) -> Result<(Vec<RawSegment>, i32), String> {
        self.state
            .full(engine::params(decode), samples)
            .map_err(|error| format!("Whisper failed: {error}"))?;
        Ok((
            engine::segments(&self.state),
            self.state.full_lang_id_from_state(),
        ))
    }
}

/// The model at `path` on the chosen graphics processor. The device comes first: listing them is
/// quick, and on a computer with none to use the app then checks the model itself, so hashing
/// hundreds of megabytes here as well only made every start slower.
fn load(path: &Path, bytes: u64, sha256: &str, allow_software: bool) -> Result<Loaded, String> {
    let (index, device) = usable_device(allow_software)?;
    load_on(index, device, path, bytes, sha256)
}

/// The graphics processor to run on: its place in ggml's list, and its name.
fn usable_device(allow_software: bool) -> Result<(usize, String), String> {
    let devices: Vec<device::Device> = whisper_rs::vulkan::list_devices()
        .into_iter()
        .map(|d| device::Device {
            name: d.name,
            memory: d.vram.total,
        })
        .collect();
    let index = device::choose(&devices, allow_software).ok_or_else(|| {
        let names: Vec<&str> = devices.iter().map(|d| d.name.as_str()).collect();
        format!("{NO_USABLE_DEVICE} (found: {names:?})")
    })?;
    Ok((index, devices[index].name.clone()))
}

fn load_on(
    index: usize,
    device: String,
    path: &Path,
    bytes: u64,
    sha256: &str,
) -> Result<Loaded, String> {
    // Check size and stream-hash before buffering the model, so an oversized or corrupt file
    // never allocates a multi-hundred-MB heap buffer.
    verify::verify_file(path, bytes, sha256, "Whisper")?;
    // whisper.cpp numbers the graphics processors it can use in ggml's order, which for Vulkan,
    // the only graphics backend built in here, is the order `usable_device` lists them in.
    let gpu_device = i32::try_from(index).map_err(|e| e.to_string())?;
    let mut params = WhisperContextParameters::default();
    params.use_gpu(true).flash_attn(true).gpu_device(gpu_device);
    // Read through Rust's filesystem API, which takes any Windows path (non-ASCII usernames
    // included), after `verify_file` has confirmed the pinned file and warmed the OS page cache.
    let data = std::fs::read(path).map_err(|e| format!("Could not read the model: {e}"))?;
    if data.len() as u64 != bytes {
        return Err("Whisper model integrity check failed".into());
    }
    let context = WhisperContext::new_from_buffer_with_params(&data, params)
        .map_err(|e| format!("Could not load the model: {e}"))?;
    drop(data);
    let state = context
        .create_state()
        .map_err(|e| format!("Could not prepare the model: {e}"))?;
    Ok(Loaded {
        context,
        state,
        device,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The app looks for the reason of a failure in these lines, and a session's log holds them.
    #[test]
    fn only_warnings_and_errors_reach_standard_error() {
        use whisper_rs_sys::*;
        assert!(explains(ggml_log_level_GGML_LOG_LEVEL_WARN));
        assert!(explains(ggml_log_level_GGML_LOG_LEVEL_ERROR));
        assert!(!explains(ggml_log_level_GGML_LOG_LEVEL_INFO));
        assert!(!explains(ggml_log_level_GGML_LOG_LEVEL_DEBUG));
    }

    #[test]
    fn a_model_that_is_not_the_pinned_file_is_refused_before_whisper_reads_it() {
        let dir = std::env::temp_dir().join(format!("whisper-vulkan-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("model.bin");
        std::fs::write(&path, b"not a model").unwrap();
        let wrong_size = load_on(0, String::new(), &path, 999, "0000").err().unwrap();
        assert!(wrong_size.contains("integrity"), "{wrong_size}");
        let refused = load_on(0, String::new(), &path, 11, "0000").err().unwrap();
        assert!(refused.contains("integrity"), "{refused}");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
