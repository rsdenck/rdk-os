// build.rs — Compila o código de inicialização em assembly (start.S)
// e o vincula ao kernel.

fn main() {
    println!("cargo:rerun-if-changed=src/start.S");

    let out_dir = std::env::var("OUT_DIR").unwrap();
    let obj_path = format!("{}/start.o", out_dir);

    let assembler = std::env::var("RDK_AS")
        .or_else(|_| std::env::var("RISCV_AS"))
        .unwrap_or_else(|_| "riscv64-linux-gnu-as".to_string());

    let status = std::process::Command::new(&assembler)
        .arg("-o")
        .arg(&obj_path)
        .arg("src/start.S")
        .status()
        .unwrap_or_else(|e| {
            panic!(
                "Falha ao executar assembler '{}': {}. Defina RDK_AS/RISCV_AS se necessário.",
                assembler, e
            )
        });

    assert!(status.success(), "Falha ao compilar start.S com {}", assembler);

    // Passa o arquivo objeto diretamente ao linker
    println!("cargo:rustc-link-arg={}", obj_path);
}
