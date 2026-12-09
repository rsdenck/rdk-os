# issues.md — Relatório de Bugs, Falhas e Problemas Encontrados (Análise Ampla)

**Data da análise:** 2026-12-09  
**Repositório analisado:** `rsdenck/rdk-os` (clone em `/home/rsdenck/rdkos/rdk-os`)  
**Método (conforme solicitado):** análise estática de código/config/docs + execução de comandos de build/test disponíveis no ambiente **sem alterar código**. Itens marcados como “não verificado neste ambiente” indicam limitação ambiental (ex.: toolchain cruzado ausente).

> Observação: esta análise foi feita “como time de engenharia + QA”, focando em bugs reais, falhas de build/test, inconsistências documentação×código e riscos funcionais evidentes.

---

## Resumo executivo

| Severidade | Qtde (principais) |
|------------|-------------------|
| Alta (build/quebra funcional) | 2 |
| Média (docs×código / API quebrada / riscos) | 4 |
| Baixa (warnings/qualidade/limpeza) | 3+ |

**Evidências de sucesso em ambiente host (verificado):**
- `cargo test -p rdkctl`: **26 testes passaram** (19 unit/lib + 0 main + 7 integration + 0 doctests). (comando executado em `/home/rsdenck/rdkos/rdk-os`)
- `cargo test -p rdk-ai-core`: **4 testes passaram** (1 em lib, 3 em bin `rdk_ai_core`), com vários warnings de código morto. (comando executado)
- `cargo build -p rdkctl`, `-p rdk-ai-core`, `-p rdk-ai-gateway`, `-p rdk-ai-ollama`, `-p rdk-ai-nvidia`: compilam em modo `dev` (com warnings). (comandos executados)
- `cargo run -p policy-test`: **FALHA DE COMPILAÇÃO** (ver ISSUE-002).

**Não verificado neste ambiente (limitação):**
- Build/run do kernel (`./build.sh`, `./test-boot.sh`) e boot em QEMU: falham por ausência de `riscv64-linux-gnu-as` / toolchain cruzado GNU exigido por `kernel/build.rs` (ver ISSUE-001). Documentação/CI indicam passos diferentes; localmente não foi possível validar boot.

---

## ISSUE-001 — Build do kernel falha sem `riscv64-linux-gnu-as` (build.rs) / dependência não documentada claramente para este caminho

**Severidade:** Alta (impede build/test do kernel neste ambiente; pode quebrar fluxo `cargo build --workspace`)  
**Onde:**
- `kernel/build.rs` (invoca `riscv64-linux-gnu-as`, monta `start.S`, passa objeto ao linker)
- `build.sh` (fluxo oficial descrito no repo: compila com `cargo build --release --target riscv64gc-unknown-none-elf` em `kernel/`, extrai bin com `rust-objcopy`)
- `.github/workflows/boot.yml` (instala `binutils-riscv64-linux-gnu`, `gcc-riscv64-linux-gnu`, QEMU, etc.)
- `README.md` / `AGENTS.md` descrevem `./build.sh` e `./test-boot.sh`, mas não listam explicitamente a dependência do assembler GNU cruzado exigida por `build.rs` em todos os casos.

**Como foi encontrado/testado:**
1. Executado em `/home/rsdenck/rdkos/rdk-os`:
   - `cargo build --workspace` → falhou em `rdk-kernel` com:  
     `thread 'main' panicked at kernel/build.rs:15:10: Falha ao executar riscv64-linux-gnu-as: Os { code: 2, kind: NotFound, message: "No such file or directory" }`
2. Executado:
   - `./build.sh` → falhou na etapa de compilação do kernel pelo mesmo motivo (build.rs tenta usar `riscv64-linux-gnu-as`).

**Impacto:**
- Desenvolvedores sem `binutils-riscv64-linux-gnu` não conseguem compilar o kernel nem via `cargo build --workspace`.
- Inconsistência: `build.sh` é apresentado como caminho principal, mas `build.rs` adiciona dependência externa GNU assembler. O fluxo pode divergir do que alguns esperam (apenas Rust toolchain + llvm-tools).

**Evidência (trecho relevante):** `kernel/build.rs` usa `Command::new("riscv64-linux-gnu-as") ... arg("src/start.S")`.

**Recomendação (não executada aqui):** documentar dependência obrigatória ou usar abordagem compatível com o toolchain Rust/llvm-tools para montar `start.S` quando possível; alinhar README/AGENTS e CI/local.

---

## ISSUE-002 — `policy-test` não compila (módulo/política não exportados do `rdk-ai-core`)

**Severidade:** Alta (quebra de build de um crate de teste/validação presente no workspace)  
**Onde:**
- `rdk-ai-core/src/lib.rs`: declara `mod policy;` (privado) e não exporta tipos de `policy` (sem `pub mod policy` nem `pub use ...`).
- `rdk-ai-core/src/policy.rs`: define `Operation`, `PolicyRule`, `PolicyEffect`, `PolicySubject`, `PolicyCondition`, `PolicyAction`, `PolicyEngine`, `ToolBroker`, `ExecutionSupervisor`, etc., mas a API não é exposta publicamente pela crate root.
- `policy-test/src/main.rs`: faz `use rdk_ai_core::{ tool_broker::ToolBroker, execution_supervisor::ExecutionSupervisor, policy::{Operation, PolicyEngine, PolicyEffect, PolicySubject, PolicyAction} };` (tenta acessar `policy` como módulo público e também `tool_broker`/`execution_supervisor` que não existem como módulos públicos exportados em `lib.rs`).
- `policy-test/Cargo.toml`: membro do workspace (`[workspace].members` inclui `"policy-test"`).

**Como foi encontrado/testado:**
1. Executado em `/home/rsdenck/rdkos/rdk-os`:
   - `cargo run -p policy-test` → falha de compilação com erros E0432/E0603, por exemplo:
     - `module 'policy' is private`
     - tentativas de usar `PolicySubject`, `PolicyAction` não reexportados/publicamente acessíveis conforme o uso.

**Impacto:**
- O crate `policy-test` (supostamente para validar M014/M015) não pode ser compilado/executado.
- Contradiz narrativa de “testes M014/M015” descrita em docs/relatórios quando dependem desse binário.

**Recomendação (não executada aqui):** expor a API de política de forma consistente (ex.: `pub mod policy;` e/ou `pub use policy::*;` / submódulos `tool_broker`, `execution_supervisor` ou consolidar em `policy`) e ajustar `policy-test` para os caminhos reais.

---

## ISSUE-003 — Inconsistência grave: documentação afirma funcionalidades do `rdk-ai-gateway` que não existem no código

**Severidade:** Média/Alta (risco de falso entendimento de estado do produto; docs enganam QA/usuários)  
**Onde (docs):**
- `DEVELOPMENT_STATUS.md`: afirma “rdk-ai-gateway v0.2.0 ✅ POST /v1/chat - rota..., GET / - health..., rate limiting..., session management via X-Session-Id...”
- `qa_report.md`: descreve endpoints, rate limiting, session management, políticas de chave, etc., como implementados/validados no contexto do gateway.
- `README.md`: menciona `RDK AI Gateway` com responsabilidades (roteamento, providers, etc.) em nível de arquitetura — mas pode dar impressão de implementação existente além do escopo descrito.

**Onde (código):**
- `rdk-ai-gateway/src/main.rs`: contém apenas comentários, constantes `VERSION = "0.1.0"`, `NAME = "RDK AI Gateway"` e `fn main()` vazio com placeholder. **Nenhum servidor HTTP**, nenhuma rota, nenhum rate limiter, nenhum gerenciamento de sessão implementado neste arquivo.

**Como foi encontrado/testado:**
1. Leitura direta de `rdk-ai-gateway/src/main.rs`.
2. Busca por termos como `axum`, `hyper`, `router`, `POST`, `chat`, `rate_limit`, `session` no diretório `rdk-ai-gateway` (inspeção) — não há implementação correspondente ao descrito nos docs (conforme conteúdo observado).

**Impacto:**
- Documentação superestima o estado (“✅ Compila” é verdade, mas “funcionalidades v0.2.0” descritas não estão no código-fonte atual).
- Planejamento/QA podem assumir capacidades inexistentes.

---

## ISSUE-004 — API de política do `rdk-ai-core` não é utilizável externamente como sugerido (módulo privado + design fragmentado)

**Severidade:** Média  
**Onde:**
- `rdk-ai-core/src/lib.rs`: `mod policy;` privado; não há reexports públicos para `PolicyEngine`, `ToolBroker`, `ExecutionSupervisor`, etc.
- `rdk-ai-core/src/policy.rs`: implementa tipos e lógica (conforme leitura), mas consumo externo fica impossível/pouco claro.
- `policy-test` (no repo) tenta usar caminhos que não correspondem à API pública real (ver ISSUE-002).

**Como foi encontrado/testado:**
- Leitura de `rdk-ai-core/src/lib.rs` e `policy.rs`.
- Tentativa de compilar/executar `policy-test`.

**Impacto:**
- Funcionalidade de política difícil de integrar/testar fora do crate de forma correta; aumenta risco de código “morto” ou duplicado.

---

## ISSUE-005 — Grande volume de código morto / warnings em `rdk-ai-core` (indício de implementação não integrada)

**Severidade:** Baixa/Média (qualidade e manutenção)  
**Onde:** `rdk-ai-core/src/policy.rs` (e possivelmente outros pontos).

**Como foi encontrado/testado:**
- `cargo build -p rdk-ai-core` e `cargo test -p rdk-ai-core` geraram múltiplos warnings de `dead_code` para enums/structs/funções (ex.: `Operation`, `PolicyRule`, `PolicyEngine`, `ToolBroker`, `ExecutionSupervisor`, métodos associados não usados, etc.).

**Impacto:**
- Dificulta leitura e sinaliza que partes importantes podem não estar conectadas ao fluxo real do sistema.

---

## ISSUE-006 — Código morto no kernel: `POLICY_ENGINE_INIT` declarado e nunca usado

**Severidade:** Baixa  
**Onde:** `kernel/src/main.rs` (em `rust_main`, próximo ao bloco comentado “M014: Integrar policy engine…”):  
- `use core::sync::atomic::AtomicBool;`  
- `static POLICY_ENGINE_INIT: AtomicBool = AtomicBool::new(false);`

**Como foi encontrado/testado:**
- Leitura de `kernel/src/main.rs`.
- Busca: `grep -rn "POLICY_ENGINE_INIT" kernel/src` retornou apenas a declaração em `main.rs`.

**Impacto:**
- Sujeira de código; pode confundir manutenção. Não observado como bug de runtime neste análise estática.

---

## ISSUE-007 — Suspeita de lógica de escalonamento em `proc::schedule_next` (revisão de código)

**Severidade:** Média (potencial bug de agendamento; requer teste em execução)  
**Onde:** `kernel/src/proc.rs`, função `schedule_next(after_pid: u32)`.

**Observações (estáticas):**
- A função considera elegíveis processos com estado `Ready` **ou** `Running` (`if p.state == ProcState::Ready || p.state == ProcState::Running { ... }`). Retornar um processo `Running` como “próximo” é semanticamente estranho em round-robin típico.
- O cálculo do índice inicial usa `start = after_pid as usize` quando `after_pid != 0` e `after_pid <= MAX_PROCS`, depois itera `off in 1..=MAX_PROCS` e faz `idx = (start + off - 1) % MAX_PROCS`. Isso pode pular o processo correto ou escolher de forma não intuitiva dependendo de como PIDs/índices são mapeados.
- Não há locks; em cenário multi-hart seria problema, mas hoje é single-hart (documentado). Ainda assim, lógica frágil.

**Como foi encontrado/testado:**
- Revisão estática do código-fonte. **Não validado em execução** neste ambiente (kernel não compilado/executado aqui).

**Impacto potencial:**
- Scheduler pode não alternar processos como esperado, causando starvation ou comportamento incorreto sob carga de múltiplos processos.

---

## ISSUE-008 — API/implementação de IPC com parâmetros ignorados e cópia de estrutura (revisão)

**Severidade:** Baixa/Média  
**Onde:** `kernel/src/ipc.rs`.

**Observações (estáticas):**
- `create_endpoint(name: &str, owner_pid: u32, _max_queue_size: usize) -> Option<u32>` ignora `_max_queue_size` e sempre usa fila fixa (`QUEUE_SLOTS`). A API pública é enganosa.
- `get_endpoint(id: u32) -> Option<Endpoint>` retorna uma **cópia** (`Endpoint` implementa `Clone/Copy` em prática via campos) — pode esconder estado mutável se usado de forma errada; porém o uso interno parece ser via índices. Ainda assim, é fácil usar mal.
- Sem sincronização: assumido single-hart; comentários/código não deixam isso explícito em todos os pontos.

**Como foi encontrado/testado:**
- Revisão estática.

**Impacto potencial:**
- Chamadores podem acreditar que controlam tamanho de fila; comportamento real é fixo.

---

## ISSUE-009 — Isolamento/memória: PMP permissivo e paginação não efetiva (gap de segurança/documentado como futuro, mas presente)

**Severidade:** Média (risco de segurança/isolamento; já reconhecido em docs, mas vale registrar como achado)  
**Onde:**
- `kernel/src/main.rs`: `setup_pmp_allow_all()` configura PMP para permitir acesso amplo (comentário indica NAPOT RWX abrangente) para U-mode.
- `kernel/src/paging.rs`: funções como `map_page_at`/`map_page` são stubs (não preenchem tabelas de forma efetiva no trecho revisado); `check_access` é simplificado; não há evidência de ativação de `satp`/paginação ativa no fluxo principal revisado.
- `AGENTS.md` menciona: “PMP precisa permitir U-mode…” e “Fortalecer isolamento…” como próximo passo; também alerta sobre load address.

**Como foi encontrado/testado:**
- Revisão estática dos arquivos listados.

**Impacto:**
- Processos em modo usuário não têm isolamento de memória robusto no estado atual (além de checks manuais parciais). Risco para qualquer evolução que assuma isolamento.

---

## ISSUE-010 — Warnings de configuração Cargo (“profiles for the non root package will be ignored”)

**Severidade:** Baixa  
**Onde:** múltiplos `Cargo.toml` de pacotes dentro do workspace (ex.: `rdkctl/Cargo.toml` mencionado nos warnings), workspace root `Cargo.toml`.

**Como foi encontrado/testado:**
- Observado em praticamente todas as execuções de `cargo ...` (build/test/run) neste repositório.

**Impacto:**
- Perfis definidos em pacotes podem ser ignorados; comportamento de build pode não corresponder à intenção. Ruído em logs.

---

## ISSUE-011 — Verificação de boot/kernel indisponível localmente (ambiente sem assembler cruzado)

**Severidade:** Informativa/Alta para confiabilidade do release local  
**Onde:** fluxo `./build.sh`, `./test-boot.sh`, `kernel/build.rs`.

**Como foi encontrado/testado:**
- Tentativas de build descritas em ISSUE-001. Não foi possível executar `./test-boot.sh` com kernel válido neste ambiente.

**Impacto:**
- Não foi possível reproduzir localmente as asserções de boot descritas em `AGENTS.md`/`DEVELOPMENT_STATUS.md`/`qa_report.md` nesta máquina; validação depende de CI ou ambiente com toolchain adequado.

---

## Observações adicionais (não classificadas como “bug” único, mas relevantes)

1. **`rdk-ai-ollama` / `rdk-ai-nvidia`:** compilam; `rdk-ai-ollama` tem `main` de demonstração e implementação de chamada “simulada” em parte do código (conforme leitura anterior) — coerente com marcos iniciais, mas docs às vezes podem soar mais completos. Não há falha de compilação observada.
2. **`rdkctl`:** suíte de testes (unit + integration) passou integralmente no ambiente host. Comportamento de diagnóstico alinhado aos testes presentes.
3. **`rdk-ai-core` bin (`src/main.rs`) testes:** 3 testes passaram (snapshot donowise, dispatch/validação de providers no escopo testado) — funcionalidade limitada ao que os testes cobrem.

---

## Comandos executados (referência rápida)

Executados a partir de `/home/rsdenck/rdkos/rdk-os` (salvo indicação):

- `cargo build --workspace` (falhou em `rdk-kernel` por `riscv64-linux-gnu-as` não encontrado)
- `./build.sh` (falhou no mesmo ponto)
- `cargo build -p rdkctl -p rdk-ai-core -p rdk-ai-gateway -p rdk-ai-ollama -p rdk-ai-nvidia -p policy-test` (policy-test falhou; outros compilaram com warnings)
- `cargo test -p rdkctl` (ok)
- `cargo test -p rdk-ai-core` (ok, com warnings)
- `cargo run -p policy-test` (falha de compilação)
- `grep -rn "POLICY_ENGINE_INIT" kernel/src` (apenas declaração)

---

*Fim do relatório.*
