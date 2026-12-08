//! Teste de integração ponta-a-ponta para `rdkctl diagnose boot`.
//!
//! Inclui um teste que usa o log gerado por um boot real em QEMU
//! (arquivo `boot.log`, produzido por `./test-boot.sh`), quando disponível.

use rdkctl::diagnose::{run_diagnosis, render_diagnosis};
use rdkctl::events::{BootState, collect_events, classify_state};
use rdkctl::provider::MockProvider;
use std::io::Cursor;
use std::process::Command;

const PROVIDER: MockProvider = MockProvider;

fn run_rdkctl(args: &[&str]) -> (i32, String, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_rdkctl"))
        .args(args)
        .output()
        .expect("falha ao executar rdkctl");
    (
        output.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&output.stdout).to_string(),
        String::from_utf8_lossy(&output.stderr).to_string(),
    )
}

#[test]
fn test_diagnose_completed_from_real_qemu_log() {
    // Teste de ponta a ponta com log real de QEMU, se disponível.
    let log_path = "boot.log";
    if std::path::Path::new(log_path).exists() {
        let (events, _raw) = collect_events(log_path).unwrap();
        assert!(!events.is_empty(), "boot.log deve conter eventos reconhecidos");

        let diag = run_diagnosis(log_path, &PROVIDER).unwrap();
        assert_eq!(diag.state, BootState::Completed);
        assert!(diag.events.iter().any(|e| e.step == "boot_ok"));
        assert!(diag.explanation.is_some());

        // Verifica a saída via CLI também.
        let (code, stdout, _stderr) = run_rdkctl(&["diagnose", "boot", log_path]);
        assert_eq!(code, 0, "CLI deve sair com 0 para boot concluído");
        assert!(stdout.contains("RDK:BOOT:OK"));
        assert!(stdout.contains("concluído"));
    } else {
        // Se não há boot.log, o teste é pulado (o log só existe após rodar test-boot.sh).
        eprintln!("AVISO: boot.log não encontrado. Teste de QEMU real pulado.");
    }
}

#[test]
fn test_diagnose_failed_panic() {
    let log_content = "RDK:SELFTEST:START\nRDK:BOOT:PANIC\n";
    let path = "/tmp/rdkctl_it_panic.log";
    std::fs::write(path, log_content).unwrap();

    let diag = run_diagnosis(path, &PROVIDER).unwrap();
    assert!(matches!(diag.state, BootState::Failed { .. }));

    let (code, stdout, _stderr) = run_rdkctl(&["diagnose", "boot", path]);
    assert_eq!(code, 1, "CLI deve sair com 1 para falha explícita");
    assert!(stdout.contains("falha explícita"));

    let _ = std::fs::remove_file(path);
}

#[test]
fn test_diagnose_inconclusive_no_final_marker() {
    let log_content = "RDK:SELFTEST:START\nRDK:SELFTEST:BSS_OK\n";
    let path = "/tmp/rdkctl_it_inconc.log";
    std::fs::write(path, log_content).unwrap();

    let diag = run_diagnosis(path, &PROVIDER).unwrap();
    assert_eq!(diag.state, BootState::Inconclusive);

    let (code, _stdout, _stderr) = run_rdkctl(&["diagnose", "boot", path]);
    assert_eq!(code, 1);

    let _ = std::fs::remove_file(path);
}

#[test]
fn test_diagnose_incomplete_empty_log() {
    let path = "/tmp/rdkctl_it_empty.log";
    std::fs::write(path, "").unwrap();

    let diag = run_diagnosis(path, &PROVIDER).unwrap();
    assert_eq!(diag.state, BootState::Incomplete);

    let _ = std::fs::remove_file(path);
}

#[test]
fn test_diagnose_free_text_ignored() {
    let log_content = "qualquer texto livre do log serial\nmais texto sem marcador\n";
    let path = "/tmp/rdkctl_it_freetext.log";
    std::fs::write(path, log_content).unwrap();

    let (events, raw) = collect_events(path).unwrap();
    assert!(events.is_empty(), "texto livre não deve gerar eventos");
    assert!(!raw.is_empty(), "linhas brutas devem ser preservadas");

    let diag = run_diagnosis(path, &PROVIDER).unwrap();
    assert_eq!(diag.state, BootState::Inconclusive);

    let _ = std::fs::remove_file(path);
}

#[test]
fn test_classify_deterministic() {
    use rdkctl::events::BootEvent;

    fn ev(step: &str, result: &str, evidence_id: &str) -> BootEvent {
        BootEvent {
            version: 1,
            step: step.to_string(),
            result: result.to_string(),
            evidence_id: evidence_id.to_string(),
        }
    }

    // Falha tem prioridade sobre sucesso.
    let events = vec![
        ev("boot_ok", "ok", "RDK:BOOT:OK"),
        ev("panic", "fail", "RDK:BOOT:PANIC"),
    ];
    assert!(matches!(classify_state(&events, &[]), BootState::Failed { .. }));

    // Sucesso sozinho.
    let events = vec![ev("boot_ok", "ok", "RDK:BOOT:OK")];
    assert_eq!(classify_state(&events, &[]), BootState::Completed);

    // Apenas intermediário (sem final).
    let events = vec![ev("selftest_done", "ok", "RDK:SELFTEST:DONE")];
    assert_eq!(classify_state(&events, &[]), BootState::Inconclusive);
}

#[test]
fn test_render_output_contains_evidence_references() {
    let log_content = "RDK:BOOT:OK\n";
    let path = "/tmp/rdkctl_it_render.log";
    std::fs::write(path, log_content).unwrap();

    let diag = run_diagnosis(path, &PROVIDER).unwrap();
    let mut out = Cursor::new(Vec::new());
    render_diagnosis(&diag, &mut out).unwrap();
    let output = String::from_utf8(out.into_inner()).unwrap();

    assert!(output.contains("RDK:BOOT:OK"), "saída deve citar a evidência");
    assert!(output.contains("evidência"), "saída deve mencionar evidências");

    let _ = std::fs::remove_file(path);
}
