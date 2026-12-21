// The command list is `include!`d rather than duplicated: `AppManifest::commands` generates an
// `allow-<command>` permission for each name, and the same list is compiled into the crate so a
// test can check it against the handler and the capability files. See `src/command_names.rs`.
include!("src/command_names.rs");

fn main() {
    link_clang_runtime_for_metal();
    build_storekit_bridge();
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(COMMANDS)),
    )
    // Declaring an app manifest is what makes Tauri enforce the ACL on the app's own commands,
    // so a failure here would silently mean an unenforced split rather than a broken build.
    .expect("failed to generate the app ACL manifest");
}

/// Compile `macos/StoreKitBridge.swift` into a static library for the Mac App Store tip jar
/// (issue #203). Runs on macOS only; Windows and Linux never invoke `swiftc`. Links against the
/// OS-provided Swift runtime in `/usr/lib/swift` (present in macOS 15+'s dyld shared cache) and
/// `StoreKit.framework`, with no Xcode rpaths or bundled dylibs.
fn build_storekit_bridge() {
    println!("cargo:rerun-if-changed=macos/StoreKitBridge.swift");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }

    let manifest_dir = std::path::PathBuf::from(
        std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR is not set"),
    );
    let out_dir = std::path::PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR is not set"));
    let swift_source = manifest_dir.join("macos").join("StoreKitBridge.swift");
    let static_lib = out_dir.join("liblive_translation_storekit.a");

    let sdk_output = std::process::Command::new("xcrun")
        .args(["--sdk", "macosx", "--show-sdk-path"])
        .output()
        .expect("failed to run xcrun --show-sdk-path");
    assert!(
        sdk_output.status.success(),
        "xcrun --show-sdk-path failed: {}",
        String::from_utf8_lossy(&sdk_output.stderr)
    );
    let sdk = std::path::PathBuf::from(String::from_utf8_lossy(&sdk_output.stdout).trim());

    let arch = match std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("x86_64") => "x86_64",
        _ => "arm64",
    };
    let swift_target = format!("{arch}-apple-macos15.0");
    let opt_flag = if std::env::var("PROFILE").as_deref() == Ok("release") {
        "-O"
    } else {
        "-Onone"
    };

    let status = std::process::Command::new("xcrun")
        .args([
            "swiftc",
            "-emit-library",
            "-static",
            "-parse-as-library",
            opt_flag,
            "-sdk",
        ])
        .arg(&sdk)
        .args([
            "-target",
            &swift_target,
            "-module-name",
            "LiveTranslationStoreKit",
            "-o",
        ])
        .arg(&static_lib)
        .arg(&swift_source)
        .status()
        .expect("failed to execute xcrun swiftc");
    assert!(
        status.success(),
        "swiftc failed to compile {}",
        swift_source.display()
    );

    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=live_translation_storekit");
    println!(
        "cargo:rustc-link-search=native={}",
        sdk.join("usr").join("lib").join("swift").display()
    );
    println!("cargo:rustc-link-lib=framework=StoreKit");
    println!("cargo:rustc-link-lib=framework=Foundation");
    println!("cargo:rustc-link-arg=-Wl,-rpath,/usr/lib/swift");
}

/// On macOS Whisper is built with Metal (`Cargo.toml`), whose code checks the system's version
/// at run time (`@available`). That compiles to a call to `__isPlatformVersionAtLeast` in
/// clang's own runtime library, which Rust does not link, so the app would fail to link; it is
/// added here, from the clang that built whisper.cpp. The same fix as Kalamu's
/// `crates/offline/build.rs`.
fn link_clang_runtime_for_metal() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    let resources = std::process::Command::new("xcrun")
        .args(["clang", "--print-resource-dir"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| std::path::PathBuf::from(String::from_utf8_lossy(&output.stdout).trim()));
    match resources {
        Some(dir) => {
            println!(
                "cargo:rustc-link-search=native={}",
                dir.join("lib").join("darwin").display()
            );
            println!("cargo:rustc-link-lib=static:-bundle=clang_rt.osx");
        }
        None => println!(
            "cargo:warning=clang's runtime library was not found: linking Whisper's Metal code may fail"
        ),
    }
}
