fn main() {
    println!("cargo:rerun-if-changed=assets");
    println!("cargo:rustc-check-cfg=cfg(has_rocks_font)");
    if std::path::Path::new("assets/chinese_rocks.ttf").exists() {
        println!("cargo:rustc-cfg=has_rocks_font");
    }
}
