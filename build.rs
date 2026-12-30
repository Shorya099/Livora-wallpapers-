use std::process::Command;
// Embeds the icon, version and manifest.
fn main() {
    let out = std::env::var("OUT_DIR").unwrap();
    let ok = ["x86_64-w64-mingw32-windres", "windres"].iter().any(|w| Command::new(w).args(["app.rc", "-O", "coff", "-o", &format!("{out}/app.o")]).status().is_ok_and(|s| s.success()));
    assert!(ok, "windres is missing: install mingw-w64");
    println!("cargo:rustc-link-arg={out}/app.o");
    for f in ["app.rc", "app.manifest", "livora.ico"] { println!("cargo:rerun-if-changed={f}"); }
}
