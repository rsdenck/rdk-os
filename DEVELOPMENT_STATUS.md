# RDK OS Development Status

## Build Status
- ✅ `cargo build -p rdk-ai-ollama -p rdk-ai-core -p rdk-ai-gateway` - ✅ Compila em 0.03s
- ✅ `cargo build -p rdk-kernel --target riscv64gc-unknown-none-elf` - ✅ Compila e boot em QEMU
- ✅ `./test-boot.sh 15` - ✅ Boot succeeds with M5 selftest (CAP:OK, IPC:OK, CAP:DENY:OK)

## Componentes Implementados

### rdk-ai-core v0.2.0 ✅
- Policy Engine com 3 regras padrão
- Tool Broker para validação de operações
- Execution Supervisor com pipeline completo
- suggest_action(), consult_service_status()
- 4 provedores: OpenAI, Anthropic, Gemini, Ollama

### rdk-ai-gateway v0.2.0 (estado atual) ⚠️
- CLI: `rdk-ai-gateway <provedor> <conteúdo> [chave]` (sem servidor HTTP embutido)
- Avaliação de política via `rdk-ai-core` antes do roteamento (negativa retorna mensagem de política negada)
- Comportamento por variáveis de ambiente: `RDK_AI_SIMULATE=1`, `RDK_AI_PQC_TUNNEL_URL`, `RDK_AI_DEV_INSECURE_CLASSICAL_TLS=1` (Ollama local suportado sem chave)

### rdk-ai-ollama v0.1.0 ✅
- Provedor local Ollama em http://localhost:11434
- Modelo padrão: llama2
- Sem chave de API necessária

### Kernel rdk-kernel v0.1.0 ✅
- ✅ Issue `invalid register 't0'` corrigida (t0 → a0 no inline assembly)
- ✅ Boot bare metal RISC-V 64-bit no QEMU virt
- ✅ M5 selftest: CAP:OK, IPC:OK, CAP:DENY:OK
- ✅ 3 processos usuário (init, svc, cli) com scheduler
- ✅ IPC endpoints + mailbox single-slot
- ✅ Syscalls: write, exit, yield, ipc endpoint_create/send/recv

### Documentação ✅
- docs/desktop.md - RDK Aurora Desktop
- docs/autonomous.md - RDK OS Autonomous
- docs/qa_report.md - Relatório QA detalhado
- ROADMAP.md - Marcos M014-M016
- DEVELOPMENT_STATUS.md - Este arquivo

## Marcos

| Marco | Título | Status | Próximos Passos |
|-------|--------|--------|-----------------|
| M014 | RDK Assistant | 🔄 Em andamento | Integrar policy engine no Assistente |
| M015 | RDK OS Autonomous | 🔄 Em andamento | Aprimorar tool broker e execution supervisor |
| M016 | RDK OS Full Release | ⏳ Pendente | Release completo das 3 edições |

## Problemas Conhecidos

### Nenhum - Todos os componentes compilando e validados
- Kernel issue resolvido: register allocation fix (t0 → a0)
- Todas as crates AI compilando corretamente
- Boot em QEMU validado

## Próximos Passos

1. **Integrar policy engine no RDK Assistant (M014)** - Conectar o policy engine desenvolvido em rdk-ai-core com o assistente de IA
2. **Continuar M015** - Aprimorar tool broker e execution supervisor com validação em QEMU
3. **Testar provedores reais** OpenAI/Anthropic/Gemini com chaves API
4. **Validar Ollama** server local em ambiente controlado
5. **Atualizar ROADMAP.md** a cada marco fechado; commitar e validar CI