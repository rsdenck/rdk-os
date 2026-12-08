fn main() {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let linker_script = format!("{}/src/linker.x", manifest_dir);
    println!("cargo:rustc-link-arg=-T{}", linker_script);
    println!("cargo:rerun-if-changed=src/linker.x");
    println!("cargo:rerun-if-changed=src/main.rs");
}
