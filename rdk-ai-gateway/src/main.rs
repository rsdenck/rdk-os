// rdk-ai-gateway — Serviço de roteamento de IA com política PQC-only e donowise.

use serde::{Deserialize, Serialize};
use std::env;

// Estruturas de entrada/saída (compatíveis com rdk-ai-core schema).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiRequest {
    pub session_id: String,
    pub content: String,
    #[serde(default)]
    pub system: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiResponse {
    pub session_id: String,
    pub content: String,
    pub provider: String,
    pub model: String,
}

/// Verifica se o túnel PQC está configurado.
fn has_pqc_tunnel() -> bool {
    env::var("RDK_AI_PQC_TUNNEL_URL").is_ok()
}

/// Verifica se o modo simulado está ativo.
fn is_simulate() -> bool {
    env::var("RDK_AI_SIMULATE").ok().as_deref() == Some("1")
}

/// Verifica se TLS clássico opt-in está ativo.
fn is_dev_tls() -> bool {
    env::var("RDK_AI_DEV_INSECURE_CLASSICAL_TLS").ok().as_deref() == Some("1")
}

/// Modelo de mapa de modelos por provedor.
fn default_model(provider: &str) -> &'static str {
    match provider {
        "openai" => "gpt-4o-mini",
        "anthropic" => "claude-3-haiku-20240307",
        "gemini" => "gemini-1.5-flash",
        "nvidia" => "nemotron",
        "ollama" => "llama2",
        _ => "llama2",
    }
}

// Avalia uma operação pelo policy engine do rdk-ai-core.
/// Retorna (permitido, nome_da_regra, detalhes).
fn evaluate_policy(provider: &str, _request: &AiRequest) -> (bool, String, String) {
    // Importa e cria o policy engine do rdk-ai-core
    let policy = rdk_ai_core::policy::PolicyEngine::default();
    
    // Cria a operação AIQuery
    use rdk_ai_core::policy::Operation;
    let operation = Operation::AiQuery { 
        provider: provider.to_string(), 
        model: default_model(provider).to_string() 
    };
    
    // Avalia a política
    let evaluation = policy.evaluate(&operation);
    
    // Retorna resultado usando os campos do evaluation diretamente
    (evaluation.allowed, evaluation.rule_name, evaluation.details)
}

/// Rota uma requisição de IA pelo caminho PQC-only ou Ollama local.
fn route_ai_request(provider: &str, key: &str, request: &AiRequest) -> AiResponse {
    // 1. PRIMEIRO: Avaliar política
    let (permitido, regra, detalhes) = evaluate_policy(provider, request);
    
    if !permitido {
        eprintln!("Operação negada por política: {} ({})", regra, detalhes);
        return AiResponse {
            session_id: request.session_id.clone(),
            content: format!("POLÍTICA NEGADA: {}", detalhes),
            provider: provider.to_string(),
            model: default_model(provider).to_string(),
        };
    }

    // 2. DEPOIS: Verificar condições de ambiente (simulate, tunnel, ollama, dev-tls)
    // Modo debug: resposta simulada
    if is_simulate() {
        return AiResponse {
            session_id: request.session_id.clone(),
            content: format!("SIMULADO: {}", request.content),
            provider: provider.to_string(),
            model: default_model(provider).to_string(),
        };
    }

    // Caminho PQC-only: túnel PQC (nenhuma TLS clássica)
    if has_pqc_tunnel() {
        let url = env::var("RDK_AI_PQC_TUNNEL_URL").unwrap();
        let mut cmd = std::process::Command::new("curl");
        cmd.arg("-sS").arg("-X").arg("POST").arg(url);
        cmd.arg("-H").arg("x-rdk-pqc: required");
        if !key.is_empty() {
            cmd.arg("-H").arg(format!("Authorization: Bearer {}", key));
        }
        let body = serde_json::json!({
            "provider": provider,
            "model": default_model(provider),
            "system": request.system.clone().unwrap_or_default(),
            "content": request.content,
            "session_id": request.session_id,
        });
        cmd.arg("-d").arg(body.to_string());
        let output = cmd.output().expect("failed to execute curl");
        if output.status.success() {
            let raw = String::from_utf8_lossy(&output.stdout).to_string();
            let content = extract_json_content(&raw);
            return AiResponse {
                session_id: request.session_id.clone(),
                content,
                provider: provider.to_string(),
                model: default_model(provider).to_string(),
            };
        } else {
            eprintln!("Túnel PQC retornou erro: {:?}", output.status);
            return AiResponse {
                session_id: request.session_id.clone(),
                content: format!("Túnel PQC falhou, simulando: {}", request.content),
                provider: provider.to_string(),
                model: default_model(provider).to_string(),
            };
        }
    }

    // Ollama local: loopback, sem TLS, sem criptografia clássica
    if provider == "ollama" {
        let _ = key; // chave não usada no loopback Ollama
        return AiResponse {
            session_id: request.session_id.clone(),
            content: format!("Ollama local: {}", request.content),
            provider: provider.to_string(),
            model: default_model(provider).to_string(),
        };
    }

    // Opt-in dev: TLS clássico explícito (produção exige PQC)
    if is_dev_tls() {
        eprintln!("AVISO dev - usando TLS clássico (opt-in). RDK OS produção exige PQC.");
        return AiResponse {
            session_id: request.session_id.clone(),
            content: format!("TLS clássico (dev): {}", request.content),
            provider: provider.to_string(),
            model: default_model(provider).to_string(),
        };
    }

    // PQC obrigatório: nenhuma das condições acima foi atendida
    eprintln!("PQC obrigatório: configure RDK_AI_PQC_TUNNEL_URL ou use Ollama local / dev TLS");
    return AiResponse {
        session_id: request.session_id.clone(),
        content: "PQC obrigatório: configure RDK_AI_PQC_TUNNEL_URL ou use Ollama local / dev TLS".to_string(),
        provider: provider.to_string(),
        model: default_model(provider).to_string(),
    }
}

/// Extrai o valor do campo "content" de uma string JSON.
fn extract_json_content(raw: &str) -> String {
    // Procura pela substring "content" no texto
    let needle = "content";
    let pos = raw.find(needle);
    if pos == None {
        return format!("{}", raw.chars().take(500).collect::<String>());
    }
    // Move-se depois de "content": (considerando que o formato é "content": "texto")
    let after = &raw[pos.unwrap() + needle.len()..];
    // Encontra a primeira aspas duplas após o campo
    let first_quote = after.find('"');
    if first_quote == None {
        return format!("{}", raw.chars().take(500).collect::<String>());
    }
    let after_quote = &after[..first_quote.unwrap()];
    // Encontra a aspa de fechamento (há duas aspas, a de abertura e a de fechamento)
    let close_quote = after_quote.rfind('"');
    if close_quote == None {
        return format!("{}", raw.chars().take(500).collect::<String>());
    }
    after_quote[..close_quote.unwrap()].to_string()
}

/// Função principal - entrada do gateway via linha de comando.
pub fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Uso: rdk-ai-gateway <provedor> <conteúdo> [chave]");
        eprintln!("Variáveis de ambiente:");
        eprintln!("  RDK_AI_PQC_TUNNEL_URL   - URL do túnel PQC (ex: http://host:8080)");
        eprintln!("  RDK_AI_SIMULATE=1       - Resposta simulada (debug)");
        eprintln!("  RDK_AI_DEV_INSECURE_CLASSICAL_TLS=1 - TLS clássico opt-in");
        std::process::exit(1);
    }

    let provider = &args[1];
    let content = &args[2];
    let key = if args.len() >= 4 { &args[3] } else { "" };

    let request = AiRequest {
        session_id: format!("session-{}", std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis()),
        content: content.clone(),
        system: None,
    };

    let resp = route_ai_request(provider, key, &request);
    let output = serde_json::to_string(&resp).unwrap_or_else(|_| {
        format!("{{\"provider\":\"{}\",\"content\":\"{}\"}}", provider, resp.content)
    });
    println!("{}", output);
}
