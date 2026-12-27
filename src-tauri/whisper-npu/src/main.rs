//! Live Translation's Whisper on a Qualcomm Hexagon NPU, through ONNX Runtime QNN.
//!
//! The app starts this program beside itself when a local Whisper session begins on Windows ARM64,
//! sends it the NPU model folder to load, then each window to decode, over standard input and
//! output (`helper_common` holds the messages and serving loop). It ends when the app closes its
//! input. Invoked with `--probe`, it checks whether ONNX Runtime + QNN find a Hexagon NPU, prints
//! the device name and exits without loading a model.

mod decoder;
mod f16;
mod lang;
mod mel;
mod ort;
mod vocab;

use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::process::ExitCode;

use helper_common::protocol::{Decode, RawSegment};
use helper_common::serve::{self, Engine};
use helper_common::verify::hex;
use sha2::{Digest, Sha256};

use crate::mel::MelExtractor;
use crate::ort::NpuSession;
use crate::vocab::Vocabulary;

/// The four files Qualcomm's precompiled NPU Whisper archive unpacks into a model folder,
/// hashed in this exact order.
pub const NPU_MODEL_FILES: [&str; 4] =
    ["encoder.onnx", "encoder.bin", "decoder.onnx", "decoder.bin"];

fn main() -> ExitCode {
    // Turn ONNX Runtime telemetry off in the environment before any library is loaded.
    // SAFETY: called at process startup on the main thread before any other threads exist.
    unsafe {
        std::env::set_var("ORT_DISABLE_TELEMETRY", "1");
    }

    let mut args = std::env::args().skip(1);
    if let Some(arg) = args.next() {
        if arg == "--probe" || arg == "--probe-software" {
            let allow_software = arg == "--probe-software";
            return match ort::probe(allow_software) {
                Ok(device) => {
                    println!("{device}");
                    ExitCode::SUCCESS
                }
                Err(message) => {
                    eprintln!("whisper-npu: {message}");
                    ExitCode::FAILURE
                }
            };
        }
        eprintln!("whisper-npu: unknown argument {arg}");
        return ExitCode::FAILURE;
    }

    serve::run::<Loaded>("whisper-npu")
}

struct Loaded {
    session: NpuSession,
    mel: MelExtractor,
    vocab: Vocabulary,
}

impl Engine for Loaded {
    fn load(path: &Path, bytes: u64, sha256: &str, allow_software: bool) -> Result<Self, String> {
        let session =
            NpuSession::load(path, allow_software, || verify_npu_dir(path, bytes, sha256))?;
        let vocab = Vocabulary::load()?;
        let mel = MelExtractor::new();
        Ok(Self {
            session,
            mel,
            vocab,
        })
    }

    fn device(&self) -> &str {
        self.session.device()
    }

    fn text_context(&self) -> i32 {
        decoder::TEXT_CONTEXT
    }

    fn tokenize(&self, text: &str) -> Option<Vec<i32>> {
        Some(self.vocab.encode(text))
    }

    fn decode(
        &mut self,
        decode: &Decode,
        samples: &[f32],
    ) -> Result<(Vec<RawSegment>, i32), String> {
        decoder::run(&mut self.session, &self.mel, &self.vocab, decode, samples)
    }
}

/// Stream-verify all four NPU model files in `dir` against the pinned total byte count and
/// domain-separated SHA-256 manifest before ONNX Runtime opens any of them.
pub fn verify_npu_dir(
    dir: &Path,
    expected_bytes: u64,
    expected_sha256: &str,
) -> Result<(), String> {
    let files = ort::validate_model_dir_layout(dir)?;
    let mut total_bytes = 0u64;
    let mut lengths = [0u64; 4];
    for (idx, name) in NPU_MODEL_FILES.iter().enumerate() {
        let len = std::fs::metadata(&files[name])
            .map_err(|e| format!("Could not read NPU model {name}: {e}"))?
            .len();
        lengths[idx] = len;
        total_bytes = total_bytes.saturating_add(len);
    }
    if total_bytes != expected_bytes {
        return Err("Whisper NPU model integrity check failed".into());
    }

    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut hashed_bytes = 0u64;
    for (idx, name) in NPU_MODEL_FILES.iter().enumerate() {
        hasher.update(name.as_bytes());
        hasher.update([0u8]);
        hasher.update(lengths[idx].to_le_bytes());

        let mut file = File::open(&files[name])
            .map_err(|e| format!("Could not read NPU model {name}: {e}"))?;
        let mut file_bytes = 0u64;
        loop {
            let n = file
                .read(&mut buf)
                .map_err(|e| format!("Could not read NPU model {name}: {e}"))?;
            if n == 0 {
                break;
            }
            file_bytes = file_bytes.saturating_add(n as u64);
            hashed_bytes = hashed_bytes.saturating_add(n as u64);
            if file_bytes > lengths[idx] || hashed_bytes > expected_bytes {
                return Err("Whisper NPU model integrity check failed".into());
            }
            hasher.update(&buf[..n]);
        }
        if file_bytes != lengths[idx] {
            return Err("Whisper NPU model integrity check failed".into());
        }
    }

    if hashed_bytes != expected_bytes || hex(&hasher.finalize()) != expected_sha256 {
        return Err("Whisper NPU model integrity check failed".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verifies_four_file_npu_manifest_and_rejects_tampering() {
        let dir = std::env::temp_dir().join(format!("whisper-npu-verify-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let mut hasher = Sha256::new();
        let mut total = 0u64;
        for (i, name) in NPU_MODEL_FILES.iter().enumerate() {
            let payload = format!("payload-{i}-{name}");
            std::fs::write(dir.join(name), payload.as_bytes()).unwrap();
            let len = payload.len() as u64;
            total += len;
            hasher.update(name.as_bytes());
            hasher.update([0u8]);
            hasher.update(len.to_le_bytes());
            hasher.update(payload.as_bytes());
        }
        let digest = hex(&hasher.finalize());

        assert!(verify_npu_dir(&dir, total, &digest).is_ok());
        assert!(verify_npu_dir(&dir, total + 1, &digest).is_err());
        assert!(verify_npu_dir(&dir, total, "0000").is_err());

        // Tamper one byte of decoder.bin.
        std::fs::write(dir.join("decoder.bin"), b"payload-3-decoder.biX").unwrap();
        assert!(verify_npu_dir(&dir, total, &digest).is_err());

        std::fs::remove_dir_all(&dir).unwrap();
    }
}
