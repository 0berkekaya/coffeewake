fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        println!("cargo:rerun-if-changed=src/battery.c");
        cc::Build::new().file("src/battery.c").compile("cw_power");
    }
}
