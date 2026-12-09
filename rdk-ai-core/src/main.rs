//! rdk-ai-core — Núcleo de IA para RDK OS.
//! Versão 0.2.0: provedores OpenAI, Anthropic, Gemini, NVIDIA e Ollama.
//! Inclui contexto "donowise": ao conectar, o provedor recebe snapshot do RDK OS
//! e instruções para atuar como dono/operador do sistema (sob policy engine).

use serde::{Deserialize, Serialize};
use thiserror::Error;

// ============================================================
// Schema unificado de entrada/saída de IA
// ============================================================

/// Snapshot mínimo do sistema enviado ao provedor (donowise).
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiRequest {
    pub session_id: String,
    pub input_type: String,
    pub content: String,
    /// Contexto do sistema (donowise). Opcional para compatibilidade.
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

fn build_prompt(request: &AiRequest) -> String {
    let sys = request
        .system
        .clone()
        .unwrap_or_else(SystemSnapshot::default_rdk)
        .owner_system_prompt();
    format!("[SYSTEM]\n{sys}\n\n[USER]\n{}", request.content)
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
// Provedores concretos (simulados, com contexto donowise)
// ============================================================

/// Provedor OpenAI
pub struct OpenAIProvider;

impl Provider for OpenAIProvider {
    fn name(&self) -> &str { "openai" }
    fn validate_key(&self, key: &str) -> Result<(), AiError> {
        if key.is_empty() || !key.starts_with("sk-") { Err(AiError::InvalidApiKey) } else { Ok(()) }
    }
    fn call(&self, request: &AiRequest) -> AiResponse {
        let _prompt = build_prompt(request);
        AiResponse {
            session_id: request.session_id.clone(),
            content: "OpenAI (donowise): contexto RDK OS recebido; pronto para operar sob policy.".into(),
            provider: self.name().into(),
            model: self.default_model().into(),
        }
    }
    fn default_model(&self) -> &str { "gpt-4o" }
}

/// Provedor Anthropic
pub struct AnthropicProvider;

impl Provider for AnthropicProvider {
    fn name(&self) -> &str { "anthropic" }
    fn validate_key(&self, key: &str) -> Result<(), AiError> {
        if key.is_empty() || !key.starts_with("sk-ant-") { Err(AiError::InvalidApiKey) } else { Ok(()) }
    }
    fn call(&self, request: &AiRequest) -> AiResponse {
        let _prompt = build_prompt(request);
        AiResponse {
            session_id: request.session_id.clone(),
            content: "Anthropic (donowise): contexto RDK OS recebido; pronto para operar sob policy.".into(),
            provider: self.name().into(),
            model: self.default_model().into(),
        }
    }
    fn default_model(&self) -> &str { "claude-3-opus" }
}

/// Provedor Gemini
pub struct GeminiProvider;

impl Provider for GeminiProvider {
    fn name(&self) -> &str { "gemini" }
    fn validate_key(&self, key: &str) -> Result<(), AiError> {
        if key.is_empty() || !key.starts_with("AIza") { Err(AiError::InvalidApiKey) } else { Ok(()) }
    }
    fn call(&self, request: &AiRequest) -> AiResponse {
        let _prompt = build_prompt(request);
        AiResponse {
            session_id: request.session_id.clone(),
            content: "Gemini (donowise): contexto RDK OS recebido; pronto para operar sob policy.".into(),
            provider: self.name().into(),
            model: self.default_model().into(),
        }
    }
    fn default_model(&self) -> &str { "gemini-1.5-flash" }
}

/// Provedor NVIDIA (build.nvidia.com / NIM)
pub struct NvidiaProvider;

impl Provider for NvidiaProvider {
    fn name(&self) -> &str { "nvidia" }
    fn validate_key(&self, key: &str) -> Result<(), AiError> {
        if key.is_empty() || !key.starts_with("nvapi-") { Err(AiError::InvalidApiKey) } else { Ok(()) }
    }
    fn call(&self, request: &AiRequest) -> AiResponse {
        let _prompt = build_prompt(request);
        AiResponse {
            session_id: request.session_id.clone(),
            content: "NVIDIA (donowise): contexto RDK OS recebido; pronto para operar sob policy.".into(),
            provider: self.name().into(),
            model: self.default_model().into(),
        }
    }
    fn default_model(&self) -> &str { "nvidia/nemotron" }
}

/// Provedor Ollama (local/nativo no RDK OS)
pub struct OllamaProvider;

impl Provider for OllamaProvider {
    fn name(&self) -> &str { "ollama" }
    fn validate_key(&self, _key: &str) -> Result<(), AiError> {
        // Ollama local não exige chave.
        Ok(())
    }
    fn call(&self, request: &AiRequest) -> AiResponse {
        let _prompt = build_prompt(request);
        AiResponse {
            session_id: request.session_id.clone(),
            content: "Ollama (donowise/local): contexto RDK OS recebido; execução local nativa.".into(),
            provider: self.name().into(),
            model: self.default_model().into(),
        }
    }
    fn default_model(&self) -> &str { "llama2" }
}

// ============================================================
// Funções de conveniência
// ============================================================

pub fn provider_for(name: &str) -> Box<dyn Provider + Send + Sync> {
    match name {
        "openai" => Box::new(OpenAIProvider),
        "anthropic" => Box::new(AnthropicProvider),
        "gemini" => Box::new(GeminiProvider),
        "nvidia" => Box::new(NvidiaProvider),
        "ollama" => Box::new(OllamaProvider),
        _ => Box::new(OpenAIProvider),
    }
}

fn curl_post_json(url: &str, auth_header: Option<&str>, extra_headers: &[(&str,&str)], body: &serde_json::Value) -> Result<String, AiError> {
    let mut cmd = std::process::Command::new("curl");
    cmd.arg("-sS").arg("-X").arg("POST").arg(url)
        .arg("-H").arg("Content-Type: application/json");
    if let Some(auth) = auth_header {
        cmd.arg("-H").arg(format!("Authorization: Bearer {}", auth));
    }
    for (k,v) in extra_headers {
        cmd.arg("-H").arg(format!("{}: {}", k, v));
    }
    cmd.arg("-d").arg(body.to_string());
    let out = cmd.output().map_err(|e| AiError::NetworkError(e.to_string()))?;
    if !out.status.success() {
        return Err(AiError::NetworkError(String::from_utf8_lossy(&out.stderr).to_string()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

fn extract_chat_content(raw: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(raw).ok()?;
    // OpenAI/NVIDIA format
    if let Some(s) = v.pointer("/choices/0/message/content").and_then(|x| x.as_str()) {
        return Some(s.to_string());
    }
    // Anthropic format
    if let Some(s) = v.pointer("/content/0/text").and_then(|x| x.as_str()) {
        return Some(s.to_string());
    }
    // Gemini format
    if let Some(s) = v.pointer("/candidates/0/content/parts/0/text").and_then(|x| x.as_str()) {
        return Some(s.to_string());
    }
    // Ollama format
    if let Some(s) = v.pointer("/message/content").and_then(|x| x.as_str()) {
        return Some(s.to_string());
    }
    None
}

fn real_http_call(provider: &str, key: &str, request: &AiRequest) -> Result<AiResponse, AiError> {
    let provider_obj = provider_for(provider);
    let model = provider_obj.default_model().to_string();
    let sys = request.system.clone().unwrap_or_else(SystemSnapshot::default_rdk).owner_system_prompt();
    let raw = match provider {
        "openai" => {
            let body = serde_json::json!({
                "model": model,
                "messages": [
                    {"role":"system","content": sys},
                    {"role":"user","content": request.content}
                ]
            });
            curl_post_json("https://api.openai.com/v1/chat/completions", Some(key), &[], &body)?
        }
        "anthropic" => {
            let body = serde_json::json!({
                "model": model,
                "max_tokens": 256,
                "system": sys,
                "messages": [{"role":"user","content": request.content}]
            });
            curl_post_json("https://api.anthropic.com/v1/messages", None,
                &[("x-api-key", key), ("anthropic-version","2023-06-01")], &body)?
        }
        "gemini" => {
            let url = format!("https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}", model, key);
            let body = serde_json::json!({
                "systemInstruction": {"parts":[{"text": sys}]},
                "contents":[{"parts":[{"text": request.content}]}]
            });
            curl_post_json(&url, None, &[], &body)?
        }
        "nvidia" => {
            let body = serde_json::json!({
                "model": model,
                "messages": [
                    {"role":"system","content": sys},
                    {"role":"user","content": request.content}
                ],
                "max_tokens": 256
            });
            curl_post_json("https://integrate.api.nvidia.com/v1/chat/completions", Some(key), &[], &body)?
        }
        "ollama" => {
            let host = std::env::var("OLLAMA_HOST").unwrap_or_else(|_| "http://127.0.0.1:11434".to_string());
            let url = format!("{}/api/chat", host.trim_end_matches('/'));
            let body = serde_json::json!({
                "model": model,
                "messages": [
                    {"role":"system","content": sys},
                    {"role":"user","content": request.content}
                ],
                "stream": false
            });
            curl_post_json(&url, None, &[], &body)?
        }
        _ => return Err(AiError::UnsupportedProvider(provider.to_string())),
    };
    let content = extract_chat_content(&raw).unwrap_or_else(|| raw.chars().take(500).collect());
    Ok(AiResponse { session_id: request.session_id.clone(), content, provider: provider.to_string(), model })
}

pub async fn send_request(provider: &str, key: &str, request: &AiRequest) -> Result<AiResponse, AiError> {
    let provider_obj = provider_for(provider);
    provider_obj.validate_key(key)?;
    // Política RDK OS: somente criptografia pós-quântica (PQC). Nada de TLS clássico no stack do RDK OS.
    // Transporte real PQC: usar túnel PQC (RDK_AI_PQC_TUNNEL_URL) ou endpoint local (Ollama/localhost).
    // Modo dev clássico (HTTPS/TLS legado) SOMENTE com opt-in explícito: RDK_AI_DEV_INSECURE_CLASSICAL_TLS=1.
    if std::env::var("RDK_AI_SIMULATE").ok().as_deref() == Some("1") {
        return Ok(provider_obj.call(request));
    }
    if let Ok(tunnel) = std::env::var("RDK_AI_PQC_TUNNEL_URL") {
        // Túnel PQC termina criptografia PQC e encaminha ao provedor; RDK OS fala apenas com o túnel.
        let body = serde_json::json!({
            "provider": provider,
            "model": provider_obj.default_model(),
            "system": request.system.clone().unwrap_or_else(SystemSnapshot::default_rdk).owner_system_prompt(),
            "content": request.content,
            "session_id": request.session_id,
        });
        let raw = curl_post_json(&tunnel, Some(key), &[("x-rdk-pqc","required")], &body)?;
        let content = extract_chat_content(&raw).unwrap_or_else(|| raw.chars().take(500).collect());
        return Ok(AiResponse { session_id: request.session_id.clone(), content, provider: provider.to_string(), model: provider_obj.default_model().to_string() });
    }
    if provider == "ollama" {
        // Ollama local: sem TLS (loopback/local). Sem criptografia clássica.
        return real_http_call(provider, key, request);
    }
    if std::env::var("RDK_AI_DEV_INSECURE_CLASSICAL_TLS").ok().as_deref() == Some("1") {
        eprintln!("rdk-ai-core: AVISO dev - usando TLS clássico (opt-in). RDK OS produção exige PQC.");
        return match real_http_call(provider, key, request) {
            Ok(resp) => Ok(resp),
            Err(e) => { eprintln!("rdk-ai-core: real HTTP falhou ({e}), usando resposta simulada"); Ok(provider_obj.call(request)) }
        };
    }
    Err(AiError::NetworkError("PQC obrigatório: configure RDK_AI_PQC_TUNNEL_URL (ou Ollama local). TLS clássico desabilitado.".to_string()))
}

pub fn new_session(session_id: String, provider: String) -> Session {
    Session::new(session_id, provider)
}

pub fn default_model(provider: &str) -> &'static str {
    match provider {
        "openai" => "gpt-4o",
        "anthropic" => "claude-3-opus",
        "gemini" => "gemini-1.5-flash",
        "nvidia" => "nvidia/nemotron",
        "ollama" => "llama2",
        _ => "gpt-4o",
    }
}

/// Cria requisição com snapshot donowise do RDK OS.
pub fn request_with_system(session_id: &str, content: &str) -> AiRequest {
    AiRequest {
        session_id: session_id.to_string(),
        input_type: "text".to_string(),
        content: content.to_string(),
        system: Some(SystemSnapshot::default_rdk()),
    }
}

// ============================================================
// Função main
// ============================================================

fn main() {
    println!("rdk-ai-core v0.2.0 - AI Core for RDK OS");
    println!("Supported providers: openai, anthropic, gemini, nvidia, ollama");
    let snap = SystemSnapshot::default_rdk();
    println!("Donowise snapshot: {} {} ({})", snap.os_name, snap.version, snap.arch);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn donowise_snapshot_has_owner_prompt() {
        let snap = SystemSnapshot::default_rdk();
        let p = snap.owner_system_prompt();
        assert!(p.contains("DONO/operador"));
        assert!(p.contains("RDK OS"));
        assert!(p.contains("policy engine"));
    }

    #[test]
    fn provider_dispatch_and_validation() {
        assert!(provider_for("nvidia").validate_key("nvapi-test").is_ok());
        assert!(provider_for("nvidia").validate_key("bad").is_err());
        assert!(provider_for("ollama").validate_key("").is_ok());
        assert!(provider_for("openai").validate_key("sk-test").is_ok());
    }

    #[test]
    fn request_with_system_includes_snapshot() {
        let req = request_with_system("s1", "status");
        assert!(req.system.is_some());
        let sys = req.system.unwrap();
        assert_eq!(sys.os_name, "RDK OS");
    }
}
