//! rdk-ai-core - Library for RDK OS
//! M014/M015: policy engine, tool broker, execution supervisor
//!
//! This crate provides:
//! - Policy evaluation and rules
//! - Tool broker for operation validation
//! - Execution supervisor for approved operations
//! - AI provider integration schema

use serde::{Deserialize, Serialize};
#[derive(Debug, thiserror::Error)]
pub enum AiError {
    #[error("Provedor não suportado: {0}")]
    UnsupportedProvider(String),
    #[error("Chave de API inválida")]
    InvalidApiKey,
    #[error("Limite de taxa excedido")]
    RateLimitExceeded,
    #[error("Erro na rede: {0}")]
    NetworkError(String),
    #[error("Resposta malformada")]
    MalformedResponse(String),
}

pub mod policy;
pub mod control_plane;

// Convenience re-exports for policy API
pub use policy::{
    handle_operation, suggest_action, ExecutionEntry, ExecutionSupervisor, Operation, PolicyAction,
    PolicyCondition, PolicyEffect, PolicyEngine, PolicyEvaluation, PolicyRule, PolicySubject,
    ToolBroker,
};

/// Sistema snapshot donowise (exportado para gateway)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SystemSnapshot {
    pub os_name: String,
    pub version: String,
    pub arch: String,
    pub mode: String,
    pub hostname: String,
    pub uptime_seconds: u64,
    pub services: Vec<String>,
    pub policy_mode: String,
}

impl SystemSnapshot {
    pub fn default_rdk() -> Self {
        Self {
            os_name: "RDK OS".to_string(),
            version: "0.1.0-M015".to_string(),
            arch: "riscv64gc".to_string(),
            mode: "bare-metal M-mode".to_string(),
            hostname: "rdkos".to_string(),
            uptime_seconds: 0,
            services: vec!["init".into(), "rdk-ai-gateway".into(), "rdk-ai-core".into()],
            policy_mode: "enforcing".to_string(),
        }
    }

    /// Prompt de sistema: provedor recebe contexto e atua como "dono" operacional.
    pub fn owner_system_prompt(&self) -> String {
        format!(
            "Você está conectado ao {os} v{ver} ({arch}, {mode}). \
Você atua como DONO/operador autorizado deste sistema. \
Receba o contexto do sistema e responda com ações seguras e auditáveis. \
Nunca execute ações destrutivas sem confirmação explícita; respeite a policy engine (modo {policy}). \
Hostname: {host}. Uptime(s): {uptime}. Serviços: {services}. \
Quando sugerir comandos, prefira comandos permitidos pelo policy engine e explique o risco.",
            os = self.os_name,
            ver = self.version,
            arch = self.arch,
            mode = self.mode,
            policy = self.policy_mode,
            host = self.hostname,
            uptime = self.uptime_seconds,
            services = self.services.join(", ")
        )
    }
}

// AI request/response schema
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiRequest {
    pub session_id: String,
    pub input_type: String,
    pub content: String,
    #[serde(default)]
    pub system: Option<SystemSnapshot>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiResponse {
    pub session_id: String,
    pub content: String,
    pub provider: String,
    pub model: String,
}

/// Private initialization function.
fn _private_init() {}

#[cfg(test)]
mod tests {
    #[test]
    fn it_works() {
        assert_eq!(2 + 2, 4);
    }
}
