//! provider.rs — Contrato mínimo de provedor para o RDK AI Gateway.
//!
//! Neste marco, o provedor é simulado (mock) e determinístico, exercitado
//! localmente e na CI. Não há chamadas externas de IA, nem credenciais.
//!
//! OpenAI e Anthropic são documentados como os primeiros adaptadores reais
//! previstos pela estratégia cloud-first (futuro).

use crate::events::BootEvent;

/// Contrato de provedor: recebe eventos estruturados e devolve uma explicação.
pub trait AiProvider: Send + Sync {
    /// Nome do provedor (para logs e depuração).
    fn name(&self) -> &str;

    /// Gera uma explicação a partir dos eventos de boot.
    ///
    /// Retorna Ok(explicação) ou Err(mensagem) se o provedor falhar.
    fn explain(&self, events: &[BootEvent]) -> Result<String, String>;
}

/// Provedor simulado (mock) determinístico.
///
/// Não faz chamadas de rede. Gera uma explicação baseada puramente nos
/// eventos recebidos. Usado localmente e na CI.
#[derive(Debug, Clone)]
pub struct MockProvider;

impl MockProvider {
    pub fn new() -> Self {
        MockProvider
    }
}

impl Default for MockProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl AiProvider for MockProvider {
    fn name(&self) -> &str {
        "rdk-ai-mock"
    }

    fn explain(&self, events: &[BootEvent]) -> Result<String, String> {
        if events.is_empty() {
            return Ok("Nenhum evento de boot foi coletado. O log pode estar vazio ou truncado.".to_string());
        }

        let mut explanation = String::new();
        explanation.push_str("Explicação do provedor simulado (rdk-ai-mock):\n");

        for ev in events {
            let desc = match ev.step.as_str() {
                "selftest_start" => "Início do autoteste de boot.",
                "bss_ok" => "A seção BSS foi zerada corretamente.",
                "mutable_data_ok" => "Leitura e escrita de dado mutável verificadas.",
                "selftest_done" => "Autoteste concluído com sucesso.",
                "boot_ok" => "Boot concluído com sucesso (RDK:BOOT:OK).",
                "panic" => "O kernel entrou em pânico durante o boot.",
                "selftest_fail" => "Falha no autoteste de boot.",
                _ => "Evento não categorizado.",
            };
            explanation.push_str(&format!(
                "  - [{}] {} (evidência: {})\n",
                ev.step, desc, ev.evidence_id
            ));
        }

        Ok(explanation)
    }
}

/// Valida referências produzidas pelo provedor: descarta explicações que
/// citem eventos inexistentes.
///
/// Retorna true se a explicação só menciona eventos que existem na lista.
pub fn validate_provider_references(explanation: &str, events: &[BootEvent]) -> bool {
    let evidence_ids: Vec<&str> = events.iter().map(|e| e.evidence_id.as_str()).collect();
    // Se a explicação menciona um evidence_id que não existe, é inválida.
    // Implementação simples: verifica se algum ID de evidência conhecido
    // aparece na explicação. (Uma implementação mais robusta faria parsing.)
    let has_known_reference = evidence_ids.iter().any(|id| explanation.contains(id));
    // Se não há nenhuma referência conhecida e há eventos, suspeita-se de
    // evidência inventada. Se não há eventos, qualquer referência é inventada.
    if events.is_empty() && !explanation.is_empty() {
        return false;
    }
    has_known_reference || events.is_empty()
}

/// Primeiros adaptadores reais previstos (estratégia cloud-first).
/// Documentação apenas — não implementados neste marco.
pub const PLANNED_ADAPTERS: &[&str] = &["rdk-ai-openai", "rdk-ai-anthropic"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mock_provider_explain() {
        let provider = MockProvider::new();
        assert_eq!(provider.name(), "rdk-ai-mock");

        let events = vec![BootEvent {
            version: 1,
            step: "boot_ok".to_string(),
            result: "ok".to_string(),
            evidence_id: "RDK:BOOT:OK".to_string(),
        }];

        let result = provider.explain(&events).unwrap();
        assert!(result.contains("RDK:BOOT:OK"));
        assert!(result.contains("boot_ok"));
    }

    #[test]
    fn test_mock_provider_empty() {
        let provider = MockProvider::new();
        let result = provider.explain(&[]).unwrap();
        assert!(result.contains("Nenhum evento"));
    }

    #[test]
    fn test_validate_references() {
        let events = vec![BootEvent {
            version: 1,
            step: "boot_ok".to_string(),
            result: "ok".to_string(),
            evidence_id: "RDK:BOOT:OK".to_string(),
        }];

        // Explicação com referência válida.
        assert!(validate_provider_references("O boot foi OK (RDK:BOOT:OK)", &events));

        // Explicação com referência inventada (evento inexistente).
        assert!(!validate_provider_references("O boot foi OK (RDK:BOOT:FAKE)", &events));

        // Sem eventos e com explicação: referência inventada.
        assert!(!validate_provider_references("alguma explicação", &[]));
    }

    #[test]
    fn test_planned_adapters() {
        assert!(PLANNED_ADAPTERS.contains(&"rdk-ai-openai"));
        assert!(PLANNED_ADAPTERS.contains(&"rdk-ai-anthropic"));
    }
}
