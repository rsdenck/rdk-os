//! diagnose.rs — Lógica de diagnóstico do comando `rdkctl diagnose boot`.

use crate::events::{classify_state, collect_events, BootState, BootEvent};
use crate::provider::{validate_provider_references, AiProvider};
use std::io::Write;

/// Resultado completo do diagnóstico.
pub struct Diagnosis {
    pub state: BootState,
    pub events: Vec<BootEvent>,
    pub explanation: Option<String>,
    pub provider_used: String,
}

/// Executa o diagnóstico a partir de um caminho de log.
///
/// Fluxo:
///   1. Coleta eventos do log serial (texto livre + JSON Lines).
///   2. Classifica o estado com lógica determinística.
///   3. Chama o provedor para gerar explicação.
///   4. Valida referências do provedor; descarta se citar eventos inexistentes.
///   5. Se o provedor falhar, mostra estado e evidências disponíveis (degraça com graça).
pub fn run_diagnosis(log_path: &str, provider: &dyn AiProvider) -> Result<Diagnosis, String> {
    let (events, raw_lines) = collect_events(log_path)?;
    let state = classify_state(&events, &raw_lines);

    let explanation = match provider.explain(&events) {
        Ok(exp) => {
            // Valida referências: descarta explicações que citem eventos inexistentes.
            if validate_provider_references(&exp, &events) {
                Some(exp)
            } else {
                // Evidência inventada: descarta a explicação do provedor.
                None
            }
        }
        Err(err) => {
            // Provedor falhou: mostra estado e evidências disponíveis.
            eprintln!("Aviso: provedor '{}' falhou: {err}", provider.name());
            None
        }
    };

    Ok(Diagnosis {
        state,
        events,
        explanation,
        provider_used: provider.name().to_string(),
    })
}

/// Renderiza o diagnóstico para o stdout (formato legível).
pub fn render_diagnosis(diag: &Diagnosis, out: &mut dyn Write) -> std::io::Result<()> {
    writeln!(out, "=== rdkctl diagnose boot ===")?;
    writeln!(out)?;

    // Estado do boot.
    let estado = match &diag.state {
        BootState::Completed => "concluído",
        BootState::Failed { .. } => "falha explícita",
        BootState::Incomplete => "captura incompleta",
        BootState::Inconclusive => "inconclusivo",
    };
    writeln!(out, "Estado do boot: {estado}")?;

    if let BootState::Failed { reason } = &diag.state {
        writeln!(out, "Motivo: {reason}")?;
    }

    writeln!(out)?;

    // Etapas observadas.
    writeln!(out, "Etapas observadas:")?;
    if diag.events.is_empty() {
        writeln!(out, "  (nenhum evento reconhecido no log)")?;
    } else {
        for ev in &diag.events {
            writeln!(out, "  - [{}] {} (evidência: {})", ev.step, ev.result, ev.evidence_id)?;
        }
    }
    writeln!(out)?;

    // Explicação com referências às evidências.
    writeln!(out, "Explicação:")?;
    if let Some(exp) = &diag.explanation {
        for line in exp.lines() {
            writeln!(out, "  {line}")?;
        }
    } else {
        writeln!(out, "  (sem explicação do provedor — mostrado apenas estado e evidências disponíveis)")?;
        // Mostra evidências disponíveis mesmo sem provedor.
        if !diag.events.is_empty() {
            writeln!(out)?;
            writeln!(out, "Evidências disponíveis no log:")?;
            for ev in &diag.events {
                writeln!(out, "  - {}: {}", ev.evidence_id, ev.step)?;
            }
        }
    }
    writeln!(out)?;

    // Provedor usado.
    writeln!(out, "Provedor: {}", diag.provider_used)?;

    Ok(())
}

/// Imprime um exemplo reproduzível (início do QEMU até rdkctl diagnose boot).
pub fn print_example() {
    println!("Exemplo reproduzível (host Linux):");
    println!("  # 1. Iniciar QEMU e capturar o log serial");
    println!("  ./run-qemu.sh > serial.log 2>&1 &");
    println!("  # (ou use ./test-boot.sh que já grava boot.log)");
    println!();
    println!("  # 2. Rodar o diagnóstico");
    println!("  ./target/release/rdkctl diagnose boot boot.log");
    println!();
    println!("  # 3. Saída esperada (boot concluído):");
    println!("     Estado do boot: concluído");
    println!("     Etapas observadas:");
    println!("       - [selftest_done] ok (evidência: RDK:SELFTEST:DONE)");
    println!("       - [boot_ok] ok (evidência: RDK:BOOT:OK)");
    println!("     Explicação:");
    println!("       Explicação do provedor simulado (rdk-ai-mock):");
    println!("         - [boot_ok] Boot concluído com sucesso (RDK:BOOT:OK). (evidência: RDK:BOOT:OK)");
    println!("     Provedor: rdk-ai-mock");
    println!();
    println!("  Adaptadores de IA previstos (cloud-first): OpenAI, Anthropic (futuro).");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::provider::{MockProvider, PLANNED_ADAPTERS};

    #[test]
    fn test_run_diagnosis_completed() {
        // Cria um log de boot concluído.
        let log_content = "RDK:SELFTEST:START\nRDK:SELFTEST:BSS_OK\nRDK:BOOT:OK\n";
        let path = "/tmp/rdkctl_test_diag_completed.log";
        std::fs::write(path, log_content).unwrap();

        let provider = MockProvider::new();
        let diag = run_diagnosis(path, &provider).unwrap();

        assert_eq!(diag.state, BootState::Completed);
        assert!(diag.explanation.is_some());
        assert_eq!(diag.provider_used, "rdk-ai-mock");
        assert!(diag.events.iter().any(|e| e.step == "boot_ok"));

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn test_run_diagnosis_failed() {
        let log_content = "RDK:BOOT:PANIC\n";
        let path = "/tmp/rdkctl_test_diag_failed.log";
        std::fs::write(path, log_content).unwrap();

        let provider = MockProvider::new();
        let diag = run_diagnosis(path, &provider).unwrap();

        assert!(matches!(diag.state, BootState::Failed { .. }));

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn test_run_diagnosis_inconclusive() {
        let log_content = "texto livre sem marcadores\n";
        let path = "/tmp/rdkctl_test_diag_inconc.log";
        std::fs::write(path, log_content).unwrap();

        let provider = MockProvider::new();
        let diag = run_diagnosis(path, &provider).unwrap();

        assert_eq!(diag.state, BootState::Inconclusive);

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn test_planned_adapters_documented() {
        assert!(PLANNED_ADAPTERS.contains(&"rdk-ai-openai"));
        assert!(PLANNED_ADAPTERS.contains(&"rdk-ai-anthropic"));
    }
}
