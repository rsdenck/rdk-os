//! rdk-ai-ollama — Adaptador Ollama para RDK OS.
//! Provedor de IA local usando servidor Ollama.
//! Versão inicial: estrutura de provedor e integração com schema unificado.

use serde::{Deserialize, Serialize};
use thiserror::Error;

// ============================================================
// Schema unificado de entrada/saída (compatível com rdk-ai-core)
// ============================================================

/// Schema unificado de entrada de IA.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiRequest {
    pub session_id: String,
    pub input_type: String,
    pub content: String,
}

/// Schema unificado de saída de IA.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiResponse {
    pub session_id: String,
    pub content: String,
}

// ============================================================
// Erros do adaptador
// ============================================================

#[derive(Debug, Clone, Error)]
pub enum OllamaError {
    #[error("Provedor não suportado: {0}")]
    UnsupportedProvider(String),
    #[error("Chave de API inválida")]
    InvalidApiKey,
    #[error("Modelo não disponível: {0}")]
    ModelNotAvailable(String),
    #[error("Erro na rede: {0}")]
    NetworkError(String),
    #[error("Resposta malformada")]
    MalformedResponse(String),
}

// ============================================================
// Traits e provedor Ollama
// ============================================================

pub trait Provider: Send + Sync {
    fn name(&self) -> &str;
    fn validate_key(&self, key: &str) -> Result<(), OllamaError>;
    fn call(&self, request: &AiRequest) -> AiResponse;
    fn default_model(&self) -> &str;
}

/// Provedor Ollama - estrutura para conexão com servidor local.
/// 
/// O Ollama roda localmente em http://localhost:11434 e oferece
/// modelos LLM de código aberto (llama2, mistral, codellama, etc.).
/// 
/// As chamadas HTTP reais ao servidor podem ser implementadas nas
/// próximas versões usando o crate reqwest.
pub struct OllamaProvider {
    /// Nome do modelo (ex: "llama2", "mistral")
    model: String,
}

impl OllamaProvider {
    /// Cria um novo provedor Ollama com modelo padrão
    pub fn new(model: &str) -> Self {
        OllamaProvider {
            model: model.to_string(),
        }
    }

    /// Retorna o nome do modelo
    pub fn model(&self) -> &str {
        &self.model
    }
}

impl Provider for OllamaProvider {
    fn name(&self) -> &str { "ollama" }

    fn validate_key(&self, _key: &str) -> Result<(), OllamaError> {
        // Ollama não utiliza chaves de API; validação básica
        Ok(())
    }

    fn call(&self, request: &AiRequest) -> AiResponse {
        // Em implementação futura, fará chamada HTTP para o servidor Ollama:
        // POST http://localhost:11434/api/chat
        // com o modelo e a mensagem do usuário.
        // Por enquanto, retorna resposta simulada.
        let truncated = if request.content.len() > 50 {
            &request.content[..50]
        } else {
            &request.content
        };
        AiResponse {
            session_id: request.session_id.clone(),
            content: format!("Ollama ({}) resposta: {}", self.model, truncated),
        }
    }

    fn default_model(&self) -> &str { &self.model }
}

// ============================================================
// Funções de conveniência
// ============================================================

/// Envia request ao provedor Ollama
pub async fn send_ollama_request(
    provider: &str, 
    _key: &str, 
    request: &AiRequest,
) -> AiResponse {
    let provider_obj: Box<dyn Provider + Send + Sync> = match provider {
        "ollama" => Box::new(OllamaProvider::new(ollama_default_model())),
        _ => Box::new(OllamaProvider::new(ollama_default_model())),
    };
    provider_obj.call(request)
}

/// Modelo padrão para Ollama
pub fn ollama_default_model() -> &'static str {
    "llama2"
}

// ============================================================
// Função main (para teste standalone)
// ============================================================

fn main() {
    println!("rdk-ai-ollama v0.1.0 - Ollama adapter for RDK OS");
    println!("Provedor local de IA usando servidor Ollama");
    println!("Modelo padrão: llama2");
    println!("Conecta em: http://localhost:11434");
}
