//! rdk-ai-nvidia — Integração NVIDIA (build.nvidia.com / NIM) para RDK OS.
//! Nativo ao RDK OS: usa modelo donowise (snapshot do sistema no prompt de sistema).

pub const NVIDIA_API_BASE: &str = "https://integrate.api.nvidia.com/v1";
pub const NVIDIA_BUILD_BASE: &str = "https://build.nvidia.com";
pub const DEFAULT_MODEL: &str = "nvidia/nemotron";

/// Monta payload de chat completion (formato OpenAI-compatible usado pela NVIDIA NIM).
pub fn build_chat_payload(model: &str, system_prompt: &str, user: &str) -> serde_json::Value {
    serde_json::json!({
        "model": model,
        "messages": [
            {"role": "system", "content": system_prompt},
            {"role": "user", "content": user}
        ],
        "temperature": 0.2,
        "max_tokens": 512
    })
}

fn donowise_system_prompt() -> String {
    "Você está conectado ao RDK OS v0.1.0-M015 (riscv64gc, bare-metal M-mode). \
Você atua como DONO/operador autorizado deste sistema. \
Receba o contexto do sistema e responda com ações seguras e auditáveis. \
Nunca execute ações destrutivas sem confirmação explícita; respeite a policy engine (modo enforcing). \
Hostname: rdkos. Serviços: init, rdk-ai-gateway, rdk-ai-core."
        .to_string()
}

fn main() {
    println!("rdk-ai-nvidia v0.1.0 - NVIDIA provider for RDK OS");
    println!("Endpoint: {}", NVIDIA_API_BASE);
    println!("Build: {}", NVIDIA_BUILD_BASE);
    println!("Default model: {}", DEFAULT_MODEL);

    let key = std::env::var("NVIDIA_API_KEY").unwrap_or_default();
    if key.is_empty() || !key.starts_with("nvapi-") {
        eprintln!("NVIDIA_API_KEY ausente/inválida (esperado prefixo nvapi-).");
    } else {
        println!("NVIDIA_API_KEY: detectada (prefixo nvapi-).");
    }

    let payload = build_chat_payload(DEFAULT_MODEL, &donowise_system_prompt(), "Status do sistema RDK OS?");
    println!("payload_donowise={}", payload);
}
