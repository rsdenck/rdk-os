# RDK OS - Autonomous Edition

## Visão Geral

O RDK OS Autonomous Edition é uma extensão do sistema operacional que provê capacidades de autonomia operacional, decisão baseada em contexto e execução independente de tarefas. Enquanto a edição Desktop foca na experiência do usuário e a edição Server foca em serviços de backend, a edição Autonomous adiciona:

- **Decision making** baseado em políticas e capabilities
- **Tool broker** que valida e aprova operações sugeridas por IA
- **Execution supervisor** que converte propostas em ações concretas
- **Audit logging** de todas as operações autônomas
- **Policy engine** que define o que o sistema pode/fazer

## Arquitetura de Autonomia

### 1. Policy Engine (Motor de Políticas)

Define as regras de negócio e segurança que governam operações autônomas.

- **Entrada**: Solicitação de operação, contexto do usuário, capabilities do serviço
- **Processo**: Avalia contra políticas definidas (JSON/YAML)
- **Saída**: Aprovação, negação com motivo, ou modificação da solicitação

**Políticas suportadas**:
- `service.restart` - Reiniciar serviço supervisionado
- `service.shutdown` - Desligar serviço
- `network.diag` - Diagnosticar conectividade de rede
- `files.read` - Ler recursos de arquivo
- `files.write` - Escrever em recursos de arquivo
- `ai.query` - Consultar provedor de IA
- `ai.suggest` - Sugerir ação baseada em análise de contexto

### 2. Tool Broker (Corretor de Ferramentas)

Valida propostas de ação contra políticas e aprovações necessárias.

```mermaid
flowchart TD
    A[Request de Ação] --> B{Validação de Policy}
    B -- Aprovada --> C[Execution Supervisor]
    B -- Negada --> D[Retorno de Erro com Motivo]
    B -- Modificada --> E[Ajuste de Parâmetros]
```

**Fluxo de trabalho**:
1. Recebe proposta da IA (ex: "reiniciar serviço de rede")
2. Consulta policy engine
3. Verifica requirements (quem pode executar, aprovações necessárias)
4. Retorna verdict: `APPROVED`, `DENIED`, `CONDITIONAL`
5. Se aprovado, encaminha ao execution supervisor

### 3. Execution Supervisor (Supervisor de Execução)

Converte propostas aprovadas em ações concretas no sistema.

**Operações suportadas**:
- `service.restart(pid)` - Reinicia processo de serviço
- `service.shutdown(pid)` - Desliga processo de serviço
- `network.restart_interface(ifname)` - Reinicia interface de rede
- `files.rotate(path)` - Rotaciona arquivo de log
- `ai.call(provider, model, prompt)` - Chama provedor de IA

**Mecanismo de segurança**:
- Every operation logged with UUID, timestamp, initiator, outcome
- Audit trail stored in immutable format
- Role-based access control para supervisor operations

### 4. Audit Logging (Auditoria)

Todos os eventos de autonomia são registrados para:

- **Forensics** - Investigar incidentes de segurança
- **Compliance** - Atender requisitos regulatórios
- **Debug** - Diagnosticar comportamento inesperado
- **Metrics** - Medir taxa de operações autônomas bem-sucedidas

**Fields de cada log entry**:
- `id` - UUID único
- `timestamp` - ISO 8601
- `initiator` - Quem/request que originou
- `operation` - Tipo de operação
- `status` - `SUCCESS`, `FAILED`, `DENIED`
- `details` - Contexto adicional
- `policy_reference` - Política que foi aplicada

## Integração com o Assistente RDK

O Assistente RDK usa o framework de autonomia para:

1. **Consultar status** dos serviços via IPC
2. **Sugerir ações** baseadas em análise de contexto
3. **Validar** se a operação é permitida pelo policy engine
4. **Executar** operações aprovadas pelo supervisor
5. **Logar** todas as ações para auditoria

**Exemplo de fluxo**:

```
usuário pergunta: "Por que o serviço de rede caiu?"
       │
       ▼
Assistente consulta service.status via IPC
       │
       ▼
Assistente analisa eventos e contexto
       │
       ▼
Assistente sugere: "Reiniciar serviço de rede?"
       │
       ▼
Policy engine valida: "Usuário tem permissão? Serviço pode ser reiniciado?"
       │
       ▼
Tool broker aprova/nega
       │
       ▼
Execution supervisor executa reinício
       │
       ▼
Assistente informa resultado ao usuário
```

## Integração com o Gateway de IA

O RDK AI Gateway suporta rotinas de autonomia:

**POST /v1/autonomous/query**
- Body: `{ "query": "analisar logs de rede", "context": {...} }`
- Response: `{ "analysis": "...", "suggested_actions": [...], "approved": true/false }`

**POST /v1/autonomous/execute**
- Body: `{ "operation": "service.restart", "pid": 123, "approval_id": "uuid" }`
- Response: `{ "result": "success", "log_entry_id": "uuid" }`

## Roadmap Relacionado

| Marco | Título | Status | Descrição |
|-------|--------|--------|-----------|
| M014 | RDK Assistant | ⏳ Pendente | Assistente de IA integrado ao desktop; integração com policy engine e tool broker |
| M015 | RDK OS Autonomous | ⏳ Pendente | Implementação completa de autonomous edition com policy engine, tool broker e execution supervisor |
| M016 | RDK OS Full Release | ⏳ Pendente | Release completo das três edições: Server, Desktop, Autonomous |

## Dependências

O Autonomous Edition depende das seguintes crates e módulos:

```toml
[dependencies]
rdk-ai-core = "0.2.0"
rdk-ai-gateway = "0.2.0"
rdk-kernel = "0.1.0"
thiserror = "1"
log = "0.10"
serde = { features = ["derive"], version = "1" }
```

## Política de Exemplo (JSON)

```json
{
  "policy_id": "rdk-os-v1",
  "version": "1.0.0",
  "rules": [
    {
      "name": "service.restart",
      "effect": "allow",
      "subject": "user",
      "condition": {
        "service_status": "exited",
        "user_role": "admin"
      },
      "action": "restart_service",
      "max_attempts": 3,
      "cool_down_seconds": 30
    },
    {
      "name": "ai.query",
      "effect": "allow",
      "subject": "any",
      "condition": {
        "provider": ["openai", "anthropic", "gemini", "ollama"]
      },
      "action": "call_ai_provider",
      "rate_limit": "10/min"
    }
  ],
  "metadata": {
    "created": "2024-01-01",
    "created_by": "rsdenck",
    "description": "Políticas padrão do RDK OS"
  }
}
```

## Primeiras Provas (QEMU)

1. **Policy validation** - Policy engine aprova/nega operações candidatas
2. **Tool broker flow** - Request → Validation → Approved/Denied → Response
3. **Execution supervisor** - Operação aprovada → Executada → Log entry criado
4. **Audit trail** - Todos os eventos logados com UUID e timestamp
5. **Assistente integrado** - Assistente RDK usa policy engine para sugerir/validar ações

## Próximos Passos

1. Implementar policy engine com parser de regras JSON/YAML
2. Implementar tool broker com validação de políticas
3. Implementar execution supervisor com operações seguras
4. Integrar no Assistente RDK (M014)
5. Implementar Autonomous Edition completa (M015)
6. Testar todos os fluxos em QEMU com o test-boot.sh

---
*Documentação gerada para RDK OS Autonomous Edition - versao planejada para M015+
