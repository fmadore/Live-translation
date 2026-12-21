//! Pinned model-file verification shared by the local helpers (`whisper-vulkan` and
//! `transcribe-helper`).

use std::io::Read;
use std::path::Path;

use sha2::{Digest, Sha256};

/// Check `path`'s length first, then stream it into SHA-256 in 64 KiB chunks so an oversized
/// or corrupt file is rejected without allocating a multi-hundred-megabyte buffer. `family`
/// names the engine in the integrity error (for example `"Whisper"` or `"Cohere"`).
pub fn verify_file(path: &Path, bytes: u64, sha256: &str, family: &str) -> Result<(), String> {
    let mut file =
        std::fs::File::open(path).map_err(|e| format!("Could not read the model: {e}"))?;
    let len = file
        .metadata()
        .map_err(|e| format!("Could not read the model: {e}"))?
        .len();
    if len != bytes {
        return Err(format!("{family} model integrity check failed"));
    }
    let mut hasher = Sha256::new();
    let mut total = 0u64;
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("Could not read the model: {e}"))?;
        if n == 0 {
            break;
        }
        total = total.saturating_add(n as u64);
        if total > bytes {
            return Err(format!("{family} model integrity check failed"));
        }
        hasher.update(&buf[..n]);
    }
    if total != bytes || hex(&hasher.finalize()) != sha256 {
        return Err(format!("{family} model integrity check failed"));
    }
    Ok(())
}

/// Lowercase hex, the form the pinned digests are written in.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verifies_matching_file_and_rejects_wrong_length_or_digest() {
        let dir = std::env::temp_dir().join(format!("helper-common-verify-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("model.bin");
        let payload = b"pinned model payload";
        std::fs::write(&path, payload).unwrap();
        let digest = hex(&Sha256::digest(payload));
        let len = payload.len() as u64;

        assert!(verify_file(&path, len, &digest, "Whisper").is_ok());

        let wrong_len = verify_file(&path, len + 1, &digest, "Whisper")
            .err()
            .unwrap();
        assert_eq!(wrong_len, "Whisper model integrity check failed");

        let wrong_hash = verify_file(&path, len, "0000", "Cohere").err().unwrap();
        assert_eq!(wrong_hash, "Cohere model integrity check failed");

        std::fs::remove_dir_all(&dir).unwrap();
    }
}
