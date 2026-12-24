fn main() {
    let target = std::env::var("TARGET").unwrap();
    let staged = std::path::Path::new("cli-dist").join(&target);
    println!("cargo:rerun-if-changed={}", staged.display());
    println!("cargo:rustc-check-cfg=cfg(cli_bundled)");
    let suffix = if target.contains("windows") {
        ".exe"
    } else {
        ""
    };
    let manifest = staged.join("notices.json");
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("notices.json");
    if manifest.exists() {
        std::fs::copy(manifest, out).unwrap();
    } else {
        std::fs::write(out, r#"{"rows":[],"texts":[]}"#).unwrap();
    }
    let binaries = ["coffeewake", "cw"].map(|name| staged.join(format!("{name}{suffix}")));
    if binaries.iter().all(|p| p.is_file()) {
        println!("cargo:rustc-cfg=cli_bundled");
        for (var, path) in ["CW_LONG", "CW_SHORT"].into_iter().zip(binaries) {
            println!(
                "cargo:rustc-env={var}={}",
                path.canonicalize().unwrap().display()
            );
        }
    }
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rerun-if-changed=src/panel.m");
        println!("cargo:rerun-if-changed=src/notices.m");
        println!("cargo:rustc-link-arg=-Wl,-weak_framework,UserNotifications");
        cc::Build::new()
            .file("src/panel.m")
            .file("src/notices.m")
            .flag("-fobjc-arc")
            .flag("-fblocks")
            .compile("cw_panel");
        println!("cargo:rustc-link-lib=framework=AppKit");
        println!("cargo:rustc-link-lib=framework=QuartzCore");
    }
    tauri_build::build()
}
