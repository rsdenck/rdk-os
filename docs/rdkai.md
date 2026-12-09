# RDK AI Provider Testing Guide

## Critical Testing Task: Real Provider Integration

**Status**: 🟡 Em andamento - Testes de provedores em andamento

**Objective**: Test all AI providers (OpenAI, Anthropic, Gemini, NVIDIA, Ollama) with real API keys for M015/M016 validation.

---

## 1. OpenAI Testing

### Configuração
```bash
# .env file
OPENAI_API_KEY=sk-proj-REDACTED
RDK_AI_PROVIDER=openai
```

### Validação de Formato
- Chave deve iniciar com `sk-`
- Comprimento esperado: variável dependendo do tipo de chave
- Formato inválido: chaves vazias são rejeitadas pelo `validate_key()`

### Próximos Passos OpenAI
- [ ] Substituir `send_request()` por chamada HTTP real para `api.openai.com/v1/chat/completions`
- [ ] Testar endpoint `/v1/chat` com modelo `gpt-4o`
- [ ] Validar response format e tokens usage
- [ ] Medir latência e taxa de erro

---

## 2. Anthropic Testing

### Configuração
```bash
# .env file
ANTHROPIC_API_KEY=sk-ant-REDACTED
RDK_AI_PROVIDER=anthropic
```

### Formato da Chave
- Deve iniciar com `sk-ant-`
- Comprimento: variável dependendo do modelo

### Provider Implementation
```rust
impl Provider for AnthropicProvider {
    fn name(&self) -> &str { "anthropic" }
    fn validate_key(&self, key: &str) -> Result<(), AiError> {
        if key.is_empty() { Err(AiError::InvalidApiKey) } else { Ok(()) }
    }
    fn default_model(&self) -> &str { "claude-3-opus" }
}
```

### Endpoint API
- `POST https://api.anthropic.com/v1/messages`
- Headers: `x-api-key`, `anthropic-version`, `content-type`

---

## 3. Gemini Testing

### Configuração
```bash
# .env file
GEMINI_API_KEY=AIza-REDACTED
RDK_AI_PROVIDER=gemini
```

### Formato da Chave
- Deve iniciar com `AIza`
- Comprimento: variável dependendo do modelo

### Provider Implementation
```rust
impl Provider for GeminiProvider {
    fn name(&self) -> &str { "gemini" }
    fn validate_key(&self, key: &str) -> Result<(), AiError> {
        if key.is_empty() { Err(AiError::InvalidApiKey) } else { Ok(()) }
    }
    fn default_model(&self) -> &str { "gemini-1.5-flash" }
}
```

### Endpoint API
- `POST https://generativelanguage.googleapis.com/v1beta/models:generateContent`
- Parâmetros: `key`, `contents`, `model`

---

## 4. NVIDIA Testing

### Visão Geral
O provedor NVIDIA acessa a plataforma de IA da NVIDIA em https://build.nvidia.com/.

### Configuração
```bash
# .env file
NVIDIA_API_KEY=nvapi-REDACTED
RDK_AI_PROVIDER=nvidia
```

### Formato da Chave
- Deve iniciar com `nvapi-`
- TOKEN fornecido: `nvapi-REDACTED`

### Provider Implementation (rdk-ai-core/src/main.rs)
```rust
impl Provider for NVIDIAProvider {
    fn name(&self) -> &str { "nvidia" }
    fn validate_key(&self, key: &str) -> Result<(), AiError> {
        if key.is_empty() || !key.starts_with("nvapi-") {
            Err(AiError::InvalidApiKey)
        } else { Ok(()) }
    }
    fn default_model(&self) -> &str { "nvidia-benchmark" }
}
```

### Endpoint API
- `POST https://build.nvidia.com/v1/inference`
- Headers: `Authorization: Bearer <TOKEN>`, `Content-Type: application/json`
- Payload example:
```json
{
  "model": "nvidia/nemotron",
  "messages": [{"role": "user", "content": "Sua pergunta aqui"}]
}
```

### Casos de Uso no RDK OS
- ✅ Inferência de modelo acelerado por NVIDIA
- ✅ Integração com drivers GPU no modo kernel/bare metal
- ✅ Execução nativa de modelos NVIDIA em RISC-V
- ✅ Integração com policy engine para decisões baseadas em aceleração

### Próximos Passos NVIDIA
- [ ] Testar conexão com https://build.nvidia.com/ usando o TOKEN fornecido
- [ ] Implementar provider::call() com reqwest para endpoint https://build.nvidia.com/v1/inference
- [ ] Validar modelo `nvidia/nemotron` ou modelos da família NVIDIA
- [ ] Testar integração com drivers GPU no QEMU RISC-V
- [ ] Validar performance de inferência vs. Ollama/Gemini
```

---

## 5. Ollama Testing

### Configuração
```bash
# .env file
RDK_AI_PROVIDER=ollama
# Nenhuma chave necessária
```

### Endpoint Local
- `HTTP://localhost:11434/api/chat`
- Method: `POST`
- Body JSON com `model`, `messages`, `stream`

### Modelos Disponíveis
- `llama2`, `mistral`, `phi3`, `codeqwen` etc.

### Testar Localmente
```bash
# Iniciar Ollama server
ollama serve

# Testar com curl
curl -X POST http://localhost:11434/api/chat \
  -d '{"model": "llama2", "messages": [{"role": "user", "content": "Olá!"}], "stream": false}'
```

### RDK OS Nativo - Rodando Ollama Dentro do Sistema

O RDK OS pode rodar o Ollama nativamente de duas formas:

#### A) Ollama como serviço integrado
```bash
# Instalar Ollama no RDK OS
curl -fsSL https://ollama.com/install.sh | sh

# Iniciar o serviço
ollama serve

# Pull de modelos
ollama pull llama2

# Usar via API local
curl -X POST http://localhost:11434/api/chat \
  -d '{"model": "llama2", "messages": [{"role": "user", "content": "Olá!"}], "stream": false}'
```

#### B) Ollama compilado para RISC-V
```bash
# Compilar Ollama para RDK OS (RISC-V 64-bit)
# Isso permite rodar inferência IA diretamente no hardware sem depender de server externo
# Benefícios:
# - Zero dependência externa
# - Inferência local completa
# - Latência mínima
# - Funciona em modo bare metal QEMU

# Exemplo de compilacao:
# cargo build --release --target riscv64gc-unknown-none-elf --bin ollama
# ou construir a partir do source: https://github.com/ollama/ollama
```

---

## 6. Checklist de Validação

- [ ] `.env` file criado com chave válida
- [ ] `RDK_AI_PROVIDER` configurado (`openai`, `anthropic`, `gemini`, `nvidia`, `ollama`)
- [ ] `cargo build -p rdk-ai-core` passa sem erros
- [ ] `cargo build -p rdk-ai-gateway` passa sem erros
- [ ] `validate_key()` aceita a chave fornecida
- [ ] Chamada HTTP real testada (pelo menos OpenAI)
- [ ] Response format validado
- [ ] Latência medida (objetivo: < 10s por request)
- [ ] Erros tratados (invalid key, rate limit, network error)

---

## 6. Arquitetura Donowise (Provider-as-Owner)

Quando o RDK OS conecta a um provedor, ele envia um **SystemSnapshot** (nome, versão, arquitetura, modo, hostname, uptime, serviços, modo de policy) e um prompt de sistema que instrui o provedor a atuar como **dono/operador autorizado** do RDK OS.

Regras de segurança (obrigatórias):
- O provedor recebe contexto, mas **não executa ações diretamente**.
- Toda ação sugerida passa pelo **policy engine** + **tool broker** + **execution supervisor**.
- Ações destrutivas exigem confirmação explícita e audit log.
- Modo `policy_mode=enforcing` por padrão.

Exemplo de snapshot (conceitual):
```json
{
  "os_name": "RDK OS",
  "version": "0.1.0-M015",
  "arch": "riscv64gc",
  "mode": "bare-metal M-mode",
  "hostname": "rdkos",
  "services": ["init", "rdk-ai-gateway", "rdk-ai-core"],
  "policy_mode": "enforcing"
}
```

## 7. Integração com o Sistema RDK

### Flow Completo (Multi-Provider)
1. Usuário/envia request via HTTP POST `/v1/chat`
2. `rdk-ai-gateway` recebe e roteia para provedor configurado em `.env`
3. `rdk-ai-core::send_request()` valida chave usando `validate_key()` e chama provider::call()
4. Provider retorna resposta estruturada `AiResponse`
5. Response é retornado ao cliente

### Policy Engine Integration (Multi-Provider)
```rust
// Validar política antes de chamar qualquer provedor
let policy_result = POLICY_ENGINE.evaluate(&Operation::AiQuery {
    provider: "openai".to_string(),  // ou "nvidia", "anthropic", "gemini", "ollama"
    model: "gpt-4o".to_string(),
});

if policy_result.allowed {
    // Chamar provedor apropriado baseado em configuração
    let response = send_request(&RDK_AI_PROVIDER, &api_key, &request).await;
    // Retornar resposta ao usuário
} else {
    // Retornar negação política
    "Operação negada por política de segurança"
}
```

### Native RDK OS Execution
- **OpenAI/Anthropic/Gemini**: Requere chaves API e conexão externar
- **NVIDIA**: Requere TOKEN nvapi-... e pode usar aceleração GPU se disponível
- **Ollama**: Funciona nativamente dentro do RDK OS (sem dependências externas)

### Native Execution Examples

#### Exemplo 1: Ollama nativo no RDK OS
```bash
# No terminal do RDK OS (QEMU ou hardware real)
# Instalar e rodar Ollama diretamente
curl -fsSL https://ollama.com/install.sh | sh
ollama serve &
ollama pull llama2

# Usar a API imediatamente
curl -s http://localhost:11434/api/chat \
  -d '{"model":"llama2","messages":[{"role":"user","content":"Olá RDK OS!"}],"stream":false}'
```

#### Exemplo 2: NVIDIA build.nativa
```bash
# Com TOKEN nvapi-REDACTED... configurado no .env
# Testar endpoint:
curl -X POST https://build.nvidia.com/v1/inference \
  -H "Authorization: Bearer nvapi-REDACTED" \
  -H "Content-Type: application/json" \
  -d '{"model":"nvidia/nemotron","messages":[{"role":"user","content":"Olá RDK OS!"}]}'
```

#### Exemplo 3: OpenAI/Anthropic/Gemini (API keys)
```bash
# Via .env configurado
source .env
cargo run -p rdk-ai-core -- --test-integration
# Ou via gateway HTTP
curl -X POST http://<gateway-ip>/v1/chat \
  -H "Content-Type: application/json" \
  -d '{"model":"gpt-4o","messages":[{"role":"user","content":"Olá RDK OS!"}]}'
```

---

**Próxima atualização**: Após teste do provedor NVIDIA e conclusão da integração Ollama nativa.