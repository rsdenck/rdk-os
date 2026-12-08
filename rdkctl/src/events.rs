//! events.rs — Formato versionado de eventos de boot e parsing do log serial.
//!
//! Formato (JSON Lines, uma linha por evento):
//!   {"version":1,"step":"selftest","result":"ok","evidence_id":"RDK:SELFTEST:BSS_OK"}
//!
//! Campos obrigatórios:
//!   - version: número da versão do formato (atualmente 1)
//!   - step: etapa do boot (ex: selftest, uart_init, boot_complete)
//!   - result: ok | fail | inconclusive
//!   - evidence_id: identificador da evidência (marcador serial emitido pelo kernel)
//!
//! Marcadores preservados do teste de QEMU (Marco 1):
//!   - RDK:BOOT:OK            -> boot concluído
//!   - RDK:BOOT:PANIC         -> falha explícita (pânico)
//!   - RDK:BOOT:SELFTEST_FAIL:*  -> falha explícita de autoteste

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;

/// Versão atual do formato de eventos.
const EVENT_FORMAT_VERSION: u32 = 1;

/// Um evento de boot estruturado.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BootEvent {
    pub version: u32,
    pub step: String,
    pub result: String,
    pub evidence_id: String,
}

/// Resultado da classificação do estado do boot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BootState {
    /// Boot concluído com sucesso (RDK:BOOT:OK presente).
    Completed,
    /// Falha explícita (RDK:BOOT:PANIC ou RDK:BOOT:SELFTEST_FAIL).
    Failed { reason: String },
    /// Captura incompleta / log truncado (sem marcador final).
    Incomplete,
    /// Estado inconclusivo: sem marcador final e sem evidência de falha.
    Inconclusive,
}

/// Marcadores reconhecidos do kernel (emitidos pela UART no Marco 1).
const MARKER_SUCCESS: &str = "RDK:BOOT:OK";
const MARKER_PANIC: &str = "RDK:BOOT:PANIC";
const MARKER_SELFTEST_FAIL_PREFIX: &str = "RDK:BOOT:SELFTEST_FAIL";

/// Mapeia um marcador serial para um evento de boot.
fn marker_to_event(marker: &str) -> Option<BootEvent> {
    let (step, result, evidence_id) = match marker {
        MARKER_SUCCESS => ("boot_ok", "ok", MARKER_SUCCESS),
        MARKER_PANIC => ("panic", "fail", MARKER_PANIC),
        m if m.starts_with(MARKER_SELFTEST_FAIL_PREFIX) => {
            ("selftest_fail", "fail", m)
        }
        m if m.starts_with("RDK:SELFTEST:BSS_OK") => ("bss_ok", "ok", m),
        m if m.starts_with("RDK:SELFTEST:MUTABLE_DATA_OK") => ("mutable_data_ok", "ok", m),
        m if m.starts_with("RDK:SELFTEST:START") => ("selftest_start", "ok", m),
        m if m.starts_with("RDK:SELFTEST:DONE") => ("selftest_done", "ok", m),
        _ => return None, // texto livre: ignorado (não é um evento reconhecido)
    };
    Some(BootEvent {
        version: EVENT_FORMAT_VERSION,
        step: step.to_string(),
        result: result.to_string(),
        evidence_id: evidence_id.to_string(),
    })
}

/// Coleta eventos de boot a partir de um arquivo de log serial.
///
/// Lê apenas eventos reconhecidos (marcadores RDK:*). Texto livre do log é
/// tratado como dado e ignorado para fins de classificação estruturada.
///
/// Retorna (eventos, linhas_brutas).
pub fn collect_events(log_path: &str) -> Result<(Vec<BootEvent>, Vec<String>), String> {
    let contents = fs::read_to_string(log_path).map_err(|e| format!("não foi possível ler o log: {e}"))?;
    let mut events = Vec::new();
    let mut raw_lines = Vec::new();

    for line in contents.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        raw_lines.push(trimmed.to_string());

        // Tenta interpretar como JSON Lines (evento estruturado emitido por ferramentas externas).
        if let Ok(event) = serde_json::from_str::<BootEvent>(trimmed) {
            if event.version == EVENT_FORMAT_VERSION {
                events.push(event);
                continue;
            }
        }

        // Caso contrário, tenta reconhecer como marcador serial do kernel (texto livre).
        if let Some(event) = marker_to_event(trimmed) {
            events.push(event);
        }
    }

    Ok((events, raw_lines))
}

/// Classifica o estado do boot com lógica determinística.
///
/// Regras:
///   - Se houver RDK:BOOT:PANIC ou qualquer RDK:BOOT:SELFTEST_FAIL -> Failed.
///   - Senão, se houver RDK:BOOT:OK -> Completed.
///   - Senão, se não houver nenhum marcador final (OK/PANIC/SELFTEST_FAIL) -> Inconclusive.
///   - Log truncado sem nenhum evento reconhecido -> Incomplete.
pub fn classify_state(events: &[BootEvent], raw_lines: &[String]) -> BootState {
    // Verifica evidência explícita de falha primeiro.
    for ev in events {
        if ev.result == "fail" {
            return BootState::Failed {
                reason: format!("evidência de falha na etapa '{}' ({})", ev.step, ev.evidence_id),
            };
        }
    }

    // Verifica sucesso.
    if events.iter().any(|ev| ev.step == "boot_ok" && ev.result == "ok") {
        return BootState::Completed;
    }

    // Sem nenhum evento reconhecido: captura incompleta.
    if events.is_empty() && raw_lines.is_empty() {
        return BootState::Incomplete;
    }

    // Sem evento de sucesso nem de falha: inconclusivo.
    BootState::Inconclusive
}

/// Agrupa eventos por etapa para exibição.
pub fn events_by_step(events: &[BootEvent]) -> HashMap<String, Vec<&BootEvent>> {
    let mut map: HashMap<String, Vec<&BootEvent>> = HashMap::new();
    for ev in events {
        map.entry(ev.step.clone()).or_default().push(ev);
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ev(step: &str, result: &str, evidence_id: &str) -> BootEvent {
        BootEvent {
            version: EVENT_FORMAT_VERSION,
            step: step.to_string(),
            result: result.to_string(),
            evidence_id: evidence_id.to_string(),
        }
    }

    #[test]
    fn test_marker_to_event_success() {
        let ev = marker_to_event("RDK:BOOT:OK").unwrap();
        assert_eq!(ev.step, "boot_ok");
        assert_eq!(ev.result, "ok");
        assert_eq!(ev.evidence_id, "RDK:BOOT:OK");
    }

    #[test]
    fn test_marker_to_event_panic() {
        let ev = marker_to_event("RDK:BOOT:PANIC").unwrap();
        assert_eq!(ev.step, "panic");
        assert_eq!(ev.result, "fail");
    }

    #[test]
    fn test_marker_to_event_selftest_fail() {
        let ev = marker_to_event("RDK:BOOT:SELFTEST_FAIL:BSS_NOT_ZEROED").unwrap();
        assert_eq!(ev.step, "selftest_fail");
        assert_eq!(ev.result, "fail");
    }

    #[test]
    fn test_marker_to_event_free_text_ignored() {
        assert!(marker_to_event("qualquer texto livre").is_none());
        assert!(marker_to_event("RDK:SELFTEST:START").is_some());
    }

    #[test]
    fn test_classify_completed() {
        let events = vec![ev("selftest_done", "ok", "RDK:SELFTEST:DONE"), ev("boot_ok", "ok", "RDK:BOOT:OK")];
        assert_eq!(classify_state(&events, &[]), BootState::Completed);
    }

    #[test]
    fn test_classify_failed_panic() {
        let events = vec![ev("panic", "fail", "RDK:BOOT:PANIC")];
        assert_eq!(classify_state(&events, &[]), BootState::Failed { reason: "evidência de falha na etapa 'panic' (RDK:BOOT:PANIC)".to_string() });
    }

    #[test]
    fn test_classify_failed_selftest() {
        let events = vec![ev("selftest_fail", "fail", "RDK:BOOT:SELFTEST_FAIL:MUTABLE_DATA")];
        matches!(classify_state(&events, &[]), BootState::Failed { .. });
    }

    #[test]
    fn test_classify_inconclusive() {
        let events = vec![ev("selftest_done", "ok", "RDK:SELFTEST:DONE")];
        assert_eq!(classify_state(&events, &[]), BootState::Inconclusive);
    }

    #[test]
    fn test_classify_incomplete() {
        assert_eq!(classify_state(&[], &[]), BootState::Incomplete);
    }

    #[test]
    fn test_collect_events_from_text_log() {
        // Cria um log temporário com marcadores do kernel.
        let log_content = "RDK:SELFTEST:START\nRDK:SELFTEST:BSS_OK\nRDK:BOOT:OK\n";
        let path = "/tmp/rdkctl_test_collect.log";
        std::fs::write(path, log_content).unwrap();
        let (events, _raw) = collect_events(path).unwrap();
        assert!(events.iter().any(|e| e.step == "boot_ok"));
        assert!(events.iter().any(|e| e.step == "bss_ok"));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn test_collect_events_from_json_log() {
        let log_content = r#"{"version":1,"step":"selftest","result":"ok","evidence_id":"RDK:SELFTEST:DONE"}"#;
        let path = "/tmp/rdkctl_test_json.log";
        std::fs::write(path, log_content).unwrap();
        let (events, _raw) = collect_events(path).unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].step, "selftest");
        let _ = std::fs::remove_file(path);
    }
}
