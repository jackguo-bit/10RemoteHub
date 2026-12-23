//! Compiles `native/BleVoice.m` (CoreBluetooth transport) and `native/NativeHud.m`
//! (AppKit non-activating floating HUD) into static libraries on macOS targets.

use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=native/BleVoice.m");
    println!("cargo:rerun-if-changed=native/NativeHud.m");
    println!("cargo:rerun-if-changed=native/FileDialog.m");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    let out = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let arch = match env::var("CARGO_CFG_TARGET_ARCH").as_deref() {
        Ok("aarch64") => "arm64",
        Ok("x86_64") => "x86_64",
        Ok(other) => panic!("unsupported macOS arch {other}"),
        Err(_) => panic!("CARGO_CFG_TARGET_ARCH"),
    };

    let compile = |src: &str, obj_name: &str, lib_name: &str| {
        let obj = out.join(obj_name);
        let lib = out.join(format!("lib{lib_name}.a"));
        let status = Command::new("clang")
            .args([
                "-c",
                "-fobjc-arc",
                "-O2",
                "-Wall",
                "-mmacosx-version-min=12.0",
                "-arch",
                arch,
            ])
            .arg(src)
            .arg("-o")
            .arg(&obj)
            .status()
            .expect("run clang");
        assert!(status.success(), "clang failed on {src}");
        let _ = std::fs::remove_file(&lib);
        let status = Command::new("ar")
            .arg("crs")
            .arg(&lib)
            .arg(&obj)
            .status()
            .expect("run ar");
        assert!(status.success(), "ar failed on {lib_name}");
        println!("cargo:rustc-link-lib=static={lib_name}");
    };

    println!("cargo:rustc-link-search=native={}", out.display());
    compile("native/BleVoice.m", "BleVoice.o", "rhblevoice");
    compile("native/NativeHud.m", "NativeHud.o", "rhnativehud");
    compile("native/FileDialog.m", "FileDialog.o", "rhfiledialog");
    println!("cargo:rustc-link-lib=framework=CoreBluetooth");
    println!("cargo:rustc-link-lib=framework=AppKit");
    println!("cargo:rustc-link-lib=framework=CoreGraphics");
    println!("cargo:rustc-link-lib=framework=Foundation");
    println!("cargo:rustc-link-lib=framework=UniformTypeIdentifiers");
}
