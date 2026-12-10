# RDK OS - Fix Log (erros encontrados e correções)

> Registro técnico de erros reais encontrados durante o desenvolvimento/CI.
> Objetivo: rastreabilidade sem perder contexto histórico.

## 2026-12-08 - CI falhando no checkout (SHA-256)

- **Sintoma (GitHub Actions, `RDK OS - Boot Test`)**: falha antes do build.
  - `fatal: couldn't find remote ref <sha>`
  - depois: `mismatched algorithms: client sha1; server sha256`
- **Causa raiz**: o repositório local/remoto está usando objetos Git SHA-256. O fluxo com `actions/checkout@v4` (fetch por SHA/ref no runner) entrou em conflito com o formato SHA-256 no ambiente do job.
- **Correção**: checkout manual no workflow com `git init --object-format=sha256` + `git fetch --depth=1 origin <branch>` + `git checkout FETCH_HEAD`.
- **Arquivos**: `.github/workflows/boot.yml`
- **Status**: corrigido (CI verde no run `48167066674`).

## 2026-12-08 - QEMU não instalado no runner (pacote mudou)

- **Sintoma**: `qemu-system-riscv64: command not found` no `test-boot.sh`.
- **Causa raiz**: no Ubuntu 24.04+ o binário `qemu-system-riscv64` está no pacote `qemu-system-riscv` (o `qemu-system-misc` não inclui RISC-V nessa geração de pacotes).
- **Correção**: instalar `qemu-system-riscv` (com fallback para `qemu-system-misc`).
- **Arquivos**: `.github/workflows/boot.yml`, `test-boot.sh` (mensagem/diagnóstico de stderr)
- **Status**: corrigido.

## 2026-12-08 - Crash M5 (illegal instruction) ao ligar wiring de syscall

- **Sintoma**: boot quebrava com `RDK:TRAP:unexpected cause=0x00000002 ... epc=0x80200830 ... tval=0x00000000 mstatus=0x00001800` e `insn=0x00000000` (observado no debug). O init de usuário não chegava a imprimir.
- **Causa raiz real**: desalinhamento de endereço de carga/link.
  - O kernel era linkado em `0x80200000`, mas o QEMU (`-bios none -kernel kernel.bin`, binário raw) carrega o raw em `0x80000000`.
  - Código PC-relativo funcionava, porém **endereços absolutos** (ex.: tabela de salto do `match` no `trap_handler`) ficaram com base `0x8020xxxx`.
  - Ao despachar syscall (jump table), o CPU saltava para `0x8020xxxx` (memória não carregada) e encontrava `0x0000` (illegal instruction).
  - O mesmo padrão explica o bug anterior (`tf`/endereços com bit `0x00200000` "apagado").
- **Correção**:
  - Linker script ajustado para carregar em `0x80000000` (coerente com QEMU raw `-kernel`).
  - Comentários de `start.S`/`linker.x` atualizados.
  - Wiring de syscalls IPC mantido inline no `trap_handler` (evita regressões desnecessárias) e validado com boot.
- **Arquivos**: `kernel/src/linker.x`, `kernel/src/start.S`, `kernel/src/main.rs`, `kernel/src/ipc.rs`
- **Status**: corrigido (boot local passa; init usuário + exit OK).

## 2026-12-08 - Higiene de contribuição

- **Sintoma**: commits no `main` continham trailer `Co-authored-by: Claude ...`.
- **Correção**: reescrita de mensagens dos commits locais no `main` (sem alterar diffs/conteúdo) e `push --force-with-lease`.
- **Observação**: o gráfico de contribuidores do GitHub pode demorar para atualizar por cache/reindexação.
- **Status**: corrigido no histórico do `main`.

## 2026-12-08 - Supervisão de serviços e IPC validado (boot estável)

- **Risco revisado**: regressão anterior de `illegal instruction` ao despachar syscall (jump table para endereço linkado errado quando binário raw era carregado em outro endereço).
- **Evidência desta entrega**:
  - Build + boot local OK após wiring completo (`endpoint_create/send/recv`, scheduler round-robin mínimo, 3 processos usuário).
  - Sem `RDK:TRAP:unexpected` no log.
  - Fluxo real usuário observado na UART:
    - `RDK:INIT:modo usuario OK` -> `RDK:PROC:exit pid=0x00000001`
    - `RDK:USER:CLI:SEND:OK` (cliente envia ping por syscall)
    - `RDK:USER:CLI:DENY:OK` (tentativa sem direito SEND negada por capability)
    - `RDK:USER:SVC:RECV:OK` (serviço recebe ping)
    - `RDK:USER:SVC:SEND:OK` (serviço responde pong)
    - `RDK:USER:CLI:PONG:OK` (cliente recebe pong)
    - `RDK:SCHED:HALT`
- **Teste de regressão fortalecido**: `test-boot.sh` agora exige ordem `BOOT_OK -> INIT_OK -> PROC_EXIT`, falha em `TRAP unexpected`/`FAIL/BAD`, e exige marcadores M5 de ping/pong/negação.
- **Status**: sem regressão observada.

## Isolamento de memória e contenção de processos

O boot passa a configurar PMP para cada processo e separa a imagem RX
da stack RW. As syscalls conferem a permissão do buffer na região do
processo corrente. O kernel salva todos os registradores inteiros e
mantém um frame separado para traps de M-mode. As imagens de usuário
passam a ser montadas pelo build a partir das fontes assembly.

A prova em `test-boot.sh` exige negação de ponteiros e três falhas
esperadas de PMP antes de validar que o IPC ping/pong ainda completa.
O teste de DHCP, TCP/UDP, IPv6 link-local e xHCI também passou com
o kernel protegido.
