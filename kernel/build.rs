// build.rs — Compila o código de inicialização em assembly (start.S)
// e o vincula ao kernel.

fn main() {
    println!("cargo:rerun-if-env-changed=RDK_AS");
    println!("cargo:rerun-if-env-changed=RISCV_AS");

    let out_dir = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    let assembler = std::env::var("RDK_AS")
        .or_else(|_| std::env::var("RISCV_AS"))
        .unwrap_or_else(|_| "riscv64-linux-gnu-as".to_string());

    for (name, source) in [
        ("start", "src/start.S"),
        ("init", "src/init.S"),
        ("svc", "src/user/svc.S"),
        ("cli", "src/user/cli.S"),
    ] {
        println!("cargo:rerun-if-changed={source}");
        let object = out_dir.join(format!("{name}.o"));
        let status = std::process::Command::new(&assembler)
            .args(["-march=rv64gc", "-mabi=lp64d", "-o"])
            .arg(&object)
            .arg(source)
            .status()
            .unwrap_or_else(|error| panic!("Falha ao executar {assembler}: {error}"));
        assert!(
            status.success(),
            "Falha ao compilar {source} com {assembler}"
        );
        println!("cargo:rustc-link-arg={}", object.display());
    }
}
