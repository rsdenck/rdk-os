# RDK OS Autonomous - Documentação de Integração IA

## Visão Geral

O RDK OS suporta integração com múltiplos provedores de IA através do rdk-ai-core, seguindo a política PQC-only (post-quantum only). Este documento descreve a integração autônoma de IA, policy engine e as capacidades do tool broker.

## Política PQC-only

A política de segurança do RDK OS exige:
- **Somente criptografia pós-quântica**: nenhuma TLS/criptografia clássica no stack do RDK OS
- **Túnel PQC (RDK_AI_PQC_TUNNEL_URL)**: caminho obrigatório para chamadas de IA em produção
- **Opt-in dev**: `RDK_AI_DEV_INSECURE_CLASSICAL_TLS=1` permite TLS clássico apenas para desenvolvimento
- **Ollama local**: loopback sem TLS, sem criptografia clássica

## Policy Engine (M014/M015)

O policy engine do rdk-ai-core gerencia autorização de operações de IA com 3 regras padrão:

1. **ai.query**: Qualquer usuário pode consultar provedores [openai, anthropic, gemini, nvidia, ollama]
2. **service.restart**: Admin pode reiniciar serviços com status "exited"
3. **default.deny**: Negação padrão para operações não cobertas pelas regras acima

## Tool Broker Fluxo

O fluxo completo de ferramentas no rdk-ai-gateway:

```
1. Recebe requisição (provider, key, content, system opt.)
2. Valida chave do provedor
3. Avalia política no PolicyEngine (evaluate_operation)
   - Se negado: retorna POLÍTICA NEGADA imediatamente
   - Se aprovado: prossegue para próximo passo
4. Verifica ambiente:
   - RDK_AI_SIMULATE=1 → resposta simulada
   - RDK_AI_PQC_TUNNEL_URL → túnel PQC com header x-rdk-pqc: required
   - provider == "ollama" → loopback local (sem TLS)
   - RDK_AI_DEV_INSECURE_CLASSICAL_TLS=1 → TLS clássico opt-in
   - Caso contrário → PQC obrigatório error
5. Retorna resposta em JSON
6. Registra execução no audit log
```

## Provedores Suportados (M008)

| Provedor | Chave API | Modelo Padrão | Validação |
|----------|-----------|---------------|-----------|
| OpenAI | `sk-...` | gpt-4o-mini | `key.starts_with("sk-")` |
| Anthropic | `sk-ant-...` | claude-3-haiku-20240307 | `key.starts_with("sk-ant-")` |
| Gemini | `AIza...` | gemini-1.5-flash | `key.starts_with("AIza")` |
| NVIDIA | `nvapi-...` | nemotron | `key.starts_with("nvapi-")` |
| Ollama | nenhuma | llama2 | sem chave obrigatória |

## Integração no Gateway (rdk-ai-gateway)

O gateway processa requisições através do fluxo:

```
route_ai_request(provider, key, request)
  ├── evaluate_policy() → (permitido, regra, detalhes)
  │   └─ Se !permitido → retorna POLÍTICA NEGADA
  ├─ is_simulate() → SIMULADO: conteúdo
  ├─ has_pqc_tunnel() → POST ao túnel PQC (x-rdk-pqc: required)
  ├─ provider == "ollama" → Ollama local loopback
  ├─ is_dev_tls() → TLS clássico (opt-in)
  └─ senão → PQC obrigatório error
```

## Exemplos de Uso

```bash
# Modo simulate (depois da política)
RDK_AI_SIMULATE=1 rdk-ai-gateway openai "teste"
# Output: {"session_id":"...","content":"SIMULADO: teste",...}

# PQC túnel (com túnel configurado)
RDK_AI_PQC_TUNNEL_URL=http://host:8080 rdk-ai-gateway openai "teste"

# Ollama local
rdk-ai-gateway ollama "teste"
# Output: {"session_id":"...","content":"Ollama local: teste",...}

# PQC obrigatório (sem configuração)
rdk-ai-gateway openai "teste"
# Output: PQC obrigatório: configure RDK_AI_PQC_TUNNEL_URL ou use Ollama local / dev TLS
```

## Critérios de Entrega M014-M015

- Policy engine com 3 regras funcionando no gateway
- Gateway roteia corretamente: simulate/PQC/Ollama/deny
- Policy deny/allow test passing via comando
- Service status query via IPC validada
- Integração host+guest (QEMU RV64 UART evidence)

## Próximos Passos

- Expandir regras do policy engine com capabilities mais granulares
- Adicionar mais provedores ou configurar endpoints reais
- Implementar sandbox de plugin execution
- Quotas e rate limits para provedores de IA
