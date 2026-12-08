// build.rs — Compila o código de inicialização em assembly (start.S)
// e o vincula ao kernel.

fn main() {
    println!("cargo:rerun-if-changed=src/start.S");
    
    let out_dir = std::env::var("OUT_DIR").unwrap();
    let obj_path = format!("{}/start.o", out_dir);
    
    let status = std::process::Command::new("riscv64-linux-gnu-as")
        .arg("-o")
        .arg(&obj_path)
        .arg("src/start.S")
        .status()
        .expect("Falha ao executar riscv64-linux-gnu-as");
    
    assert!(status.success(), "Falha ao compilar start.S");
    
    // Passa o arquivo objeto diretamente ao linker
    println!("cargo:rustc-link-arg={}", obj_path);
}
