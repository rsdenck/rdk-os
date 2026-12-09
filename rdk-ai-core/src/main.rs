//! rdk-ai-core — Núcleo de IA para RDK OS.
//! Versão 0.2.0: estrutura base com provedores OpenAI, Anthropic, Gemini.

use serde::{Deserialize, Serialize};
use thiserror::Error;

// ============================================================
// Schema unificado de entrada/saída de IA
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiRequest {
    pub session_id: String,
    pub input_type: String,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiResponse {
    pub session_id: String,
    pub content: String,
}

// ============================================================
// Erros do núcleo de IA
// ============================================================

#[derive(Debug, Clone, Error)]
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

// ============================================================
// Traits para provedores de IA
// ============================================================

pub trait Provider: Send + Sync {
    fn name(&self) -> &str;
    fn validate_key(&self, key: &str) -> Result<(), AiError>;
    fn call(&self, request: &AiRequest) -> AiResponse;
    fn default_model(&self) -> &str;
}

// ============================================================
// Contexto de sessão
// ============================================================

#[derive(Debug, Clone)]
pub struct Session {
    pub id: String,
    pub last_activity: std::time::Instant,
    pub provider: String,
    pub history: Vec<String>,
}

impl Session {
    pub fn new(session_id: String, provider: String) -> Self {
        Session {
            id: session_id,
            last_activity: std::time::Instant::now(),
            provider,
            history: Vec::new(),
        }
    }

    pub fn touch(&mut self) {
        self.last_activity = std::time::Instant::now();
    }

    pub fn add_history(&mut self, message: String) {
        self.history.push(message);
    }
}

// ============================================================
// Provedores concretos (simulados)
// ============================================================

/// Provedor OpenAI
pub struct OpenAIProvider;

impl Provider for OpenAIProvider {
    fn name(&self) -> &str { "openai" }
    fn validate_key(&self, key: &str) -> Result<(), AiError> {
        if key.is_empty() { Err(AiError::InvalidApiKey) } else { Ok(()) }
    }
    fn call(&self, _request: &AiRequest) -> AiResponse {
        AiResponse { session_id: "s1".into(), content: "OpenAI resposta".into() }
    }
    fn default_model(&self) -> &str { "gpt-4o" }
}

/// Provedor Anthropic
pub struct AnthropicProvider;

impl Provider for AnthropicProvider {
    fn name(&self) -> &str { "anthropic" }
    fn validate_key(&self, key: &str) -> Result<(), AiError> {
        if key.is_empty() { Err(AiError::InvalidApiKey) } else { Ok(()) }
    }
    fn call(&self, _request: &AiRequest) -> AiResponse {
        AiResponse { session_id: "s1".into(), content: "Anthropic resposta".into() }
    }
    fn default_model(&self) -> &str { "claude-3-opus" }
}

/// Provedor Gemini
pub struct GeminiProvider;

impl Provider for GeminiProvider {
    fn name(&self) -> &str { "gemini" }
    fn validate_key(&self, key: &str) -> Result<(), AiError> {
        if key.is_empty() { Err(AiError::InvalidApiKey) } else { Ok(()) }
    }
    fn call(&self, _request: &AiRequest) -> AiResponse {
        AiResponse { session_id: "s1".into(), content: "Gemini resposta".into() }
    }
    fn default_model(&self) -> &str { "gemini-1.5-flash" }
}

// ============================================================
// Funções de conveniência
// ============================================================

pub async fn send_request(provider: &str, _key: &str, request: &AiRequest) -> AiResponse {
    let provider_obj: Box<dyn Provider + Send + Sync> = match provider {
        "openai" => Box::new(OpenAIProvider),
        "anthropic" => Box::new(AnthropicProvider),
        "gemini" => Box::new(GeminiProvider),
        _ => Box::new(OpenAIProvider),
    };
    provider_obj.call(request)
}

pub fn new_session(session_id: String, provider: String) -> Session {
    Session::new(session_id, provider)
}

pub fn default_model(provider: &str) -> &'static str {
    match provider {
        "openai" => "gpt-4o",
        "anthropic" => "claude-3-opus",
        "gemini" => "gemini-1.5-flash",
        _ => "gpt-4o",
    }
}

// ============================================================
// Função main
// ============================================================

fn main() {
    println!("rdk-ai-core v0.2.0 - AI Core for RDK OS");
    println!("Supported providers: openai, anthropic, gemini");
}
