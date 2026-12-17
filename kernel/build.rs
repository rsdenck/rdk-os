// build.rs: Compila o código de inicialização em assembly (start.S)
// e o vincula ao kernel.

fn main() {
    println!("cargo:rerun-if-env-changed=RDK_AS");
    println!("cargo:rerun-if-env-changed=RISCV_AS");
    println!("cargo:rerun-if-env-changed=RDK_STORAGE_SOAK_ROUNDS");
    println!("cargo:rerun-if-env-changed=RDK_OOM_SOAK_ROUNDS");

    let oom_rounds = std::env::var("RDK_OOM_SOAK_ROUNDS")
        .unwrap_or_else(|_| "100".to_owned())
        .parse::<usize>()
        .expect("RDK_OOM_SOAK_ROUNDS precisa ser inteiro");
    assert!(matches!(oom_rounds, 100 | 500 | 1000),
        "RDK_OOM_SOAK_ROUNDS aceita 100, 500 ou 1000");
    println!("cargo:rustc-env=RDK_OOM_SOAK_ROUNDS={oom_rounds}");

    // Linker scripts are passed through rustflags, outside Cargo's source
    // dependency graph. Track and fingerprint the script so an incremental
    // build cannot silently retain an ELF produced with older permissions.
    let linker_script = std::path::Path::new("src/linker.x");
    println!("cargo:rerun-if-changed={}", linker_script.display());
    let linker_bytes = std::fs::read(linker_script).expect("read linker script");
    let linker_fingerprint = linker_bytes.iter().fold(0xcbf29ce484222325u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
    });
    println!("cargo:rustc-env=RDK_LINKER_SCRIPT_FINGERPRINT={linker_fingerprint:016x}");

    // Host unit tests exercise architecture-independent policy and process
    // bookkeeping; RISC-V entry/user assembly is linked only into the kernel
    // image and cannot be mixed into the host test executable.
    if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() != Ok("riscv64") {
        return;
    }

    let out_dir = std::path::PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR"));
    let assembler = std::env::var("RDK_AS")
        .or_else(|_| std::env::var("RISCV_AS"))
        .unwrap_or_else(|_| "riscv64-linux-gnu-as".to_string());

    for (name, source) in [
        ("start", "src/start.S"),
        ("init", "src/init.S"),
        ("svc", "src/user/svc.S"),
        ("cli", "src/user/cli.S"),
        ("storage_peer", "src/user/storage_peer.S"),
    ] {
        println!("cargo:rerun-if-changed={source}");
        let object = out_dir.join(format!("{name}.o"));
        let mut command = std::process::Command::new(&assembler);
        command.args(["-march=rv64gc", "-mabi=lp64d"]);
        if name == "storage_peer"
            && std::env::var_os("CARGO_FEATURE_STORAGE_SOAK_SELFTEST").is_some()
        {
            let rounds = std::env::var("RDK_STORAGE_SOAK_ROUNDS")
                .unwrap_or_else(|_| "1024".to_owned())
                .parse::<u32>()
                .expect("RDK_STORAGE_SOAK_ROUNDS precisa ser inteiro");
            assert!(
                rounds == 1024 || rounds == 10_000,
                "RDK_STORAGE_SOAK_ROUNDS aceita 1024 ou 10000"
            );
            command.arg(format!("--defsym=RDK_STORAGE_PEER_ROUNDS={rounds}"));
        }
        let status = command
            .arg("-o")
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

    // Link one fixed-address ET_EXEC per isolated probe slot.
    println!("cargo:rerun-if-changed=src/user/elf_probe.S");
    println!("cargo:rerun-if-changed=src/user/elf_probe.ld");
    let object = out_dir.join("elf_probe.o");
    assert!(std::process::Command::new(&assembler)
        .args(["-march=rv64gc", "-mabi=lp64d", "-o"])
        .arg(&object).arg("src/user/elf_probe.S").status().unwrap().success());
    for i in 0..5 {
        let slot = 0x8078_0000u32 + i * 0x10000;
        assert!(std::process::Command::new("riscv64-linux-gnu-ld")
            .args(["--no-relax", "-z", "max-page-size=4096", "-T", "src/user/elf_probe.ld"])
            .arg(format!("--defsym=slot={slot}"))
            .arg(&object).arg("-o").arg(out_dir.join(format!("probe{i}.elf")))
            .status().unwrap().success());
    }
}
