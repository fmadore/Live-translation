//! Embeds `app.manifest` into `whisper-npu.exe` on Windows MSVC so the process runs with the
//! UTF-8 active code page that ONNX Runtime's QNN execution provider needs for non-ASCII paths.

use std::ffi::OsStr;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=app.manifest");
    if std::env::var_os("CARGO_CFG_TARGET_OS").as_deref() == Some(OsStr::new("windows"))
        && std::env::var_os("CARGO_CFG_TARGET_ENV").as_deref() == Some(OsStr::new("msvc"))
        && let Some(dir) = std::env::var_os("CARGO_MANIFEST_DIR")
    {
        let manifest = PathBuf::from(dir).join("app.manifest");
        println!("cargo:rustc-link-arg-bin=whisper-npu=/MANIFEST:EMBED");
        println!(
            "cargo:rustc-link-arg-bin=whisper-npu=/MANIFESTINPUT:{}",
            manifest.display()
        );
    }
}
