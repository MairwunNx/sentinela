//! ONNX Runtime's prebuilt library for macOS calls `__isPlatformVersionAtLeast` from the clang runtime, which rustc
//! doesn't link by itself: link it on macOS, so `cargo run` works on a Mac. Linux needs nothing.

use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    let Ok(output) = Command::new("xcrun").args(["clang", "-print-resource-dir"]).output() else { return };
    let dir = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if !dir.is_empty() {
        println!("cargo:rustc-link-search=native={dir}/lib/darwin");
        println!("cargo:rustc-link-lib=static=clang_rt.osx");
    }
}
