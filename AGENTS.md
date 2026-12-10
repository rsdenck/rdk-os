# RDK OS - Contexto para agentes

## Estado atual (2026-12-10)
- **Marco atual:** M004 concluído; M005 em andamento. IPC com fila limitada por endpoint, isolamento PMP, IDs de processo monotônicos e reinício limitado de serviço após fault passaram em QEMU. A política ainda está no broker do kernel; init userspace supervisor e delegação/revogação de capabilities faltam.
- **Branch:** `main` (remote `origin=https://github.com/rsdenck/rdk-os`)
- **Validação local:** `./build.sh` e `./test-boot.sh 15` passam.
- **CI:** GitHub Actions `RDK OS - CI/CD` verde no `main` (último run verificado antes desta entrega: `48583423363`).

## O que funciona
- Boot bare metal RISC-V 64-bit no QEMU virt (`-machine virt -cpu rv64 -bios none -kernel kernel.bin`).
- Marcador de sucesso: `RDK:BOOT:OK`.
- M3: bump allocator + estruturas Sv39 (`kernel/src/mem.rs`, `kernel/src/paging.rs`).
- M4: `TrapFrame`/processos/handles (`kernel/src/proc.rs`), trap vector M-mode (`kernel/src/start.S`), init usuário (`kernel/src/init.S`/`init_bin.rs`) executa `write` e `exit` via `ecall`.
- M5 (base): `kernel/src/ipc.rs` com endpoints, ring buffer de até quatro mensagens por endpoint e validação por direitos; provas `RDK:M5:CAP:OK`, `RDK:M5:IPC:OK`, `RDK:M5:CAP:DENY:OK`, `RDK:M5:IPC:QUEUE:OK`.
- M5 (syscalls): `endpoint_create/send/recv` (10/11/12) roteadas no `trap_handler` (inline) com checagem de handle/direito, limites de buffer/ponteiro de usuário e identidade do remetente vinda do kernel.
- M5 (fluxo usuário real): 3 processos usuário (`init`, `svc`, `cli`) com scheduler round-robin mínimo (yield/exit). Prova real na UART: `CLI:SEND -> CLI:DENY -> SVC:RECV -> SVC:SEND -> CLI:PONG`.
- M5 (recuperação): broker `kernel/src/service.rs` reinicia uma vez o `svc` faulted, cria PID monotônico novo, restaura imagem/handles e preserva IDs de endpoint; cliente conclui ping/pong após a falha (`RDK:M5:SERVICE:RESTART:OK`).

## Comandos
- Build: `./build.sh` (produz `kernel.bin`)
- Teste de boot: `./test-boot.sh 10` (ou `15`) 
- Log serial: `boot.log`
- CI logs: `gh run list --limit 5` / `gh run view <id> --log-failed`

## Decisões/armadilhas importantes
- **M-mode somente** (sem OpenSBI/SBI). CSRs de trap: `mepc/mcause/mtval/mstatus` (não S-mode).
- `mtvec` aponta para `trap_vector` em `kernel/src/start.S`; `trap_vector` salva em `TrapFrame` e chama `trap_handler(tf_ptr) -> tf_ptr`.
- `mscratch` guarda ponteiro do `TrapFrame` do processo atual; `0` = trap vindo do kernel.
- `context_restore` configura `mscratch`, restaura `mepc/mstatus` e faz `mret`. Para entrar em U-mode: `mstatus = MPIE|MPP=U` (`0x80`).
- **PMP** precisa permitir U-mode: `setup_pmp_allow_all()` em `main.rs` (NAPOT RWX).
- **Endereço de carga (CRÍTICO):** QEMU `-bios none -kernel kernel.bin` (raw) carrega em `0x80000000`. O `linker.x` deve usar `0x80000000`. Se linkar em `0x80200000`, código PC-relativo pode "funcionar" mas jump tables/endereços absolutos quebram (sintoma: `illegal instruction`, `epc`/ponteiros com offset errado).
- Init de usuário é blob PC-relativo copiado para `0x80400000` (`USER_INIT_ADDR`), stack em `0x80410000`.
- `TrapFrame` mantém nomes `sepc/sstatus/stval/scause` por compat, mas carregam valores M-mode.

## Próximos passos (M005)
1. Implementar `grant/revoke` de capabilities e testes de acesso negado/autorizado em userspace.
2. Mover registro, política e decisão de reinício para um processo init real em userspace; o broker atual é limitado, kernel-side e permite uma tentativa.
3. Separar melhor identidade de processo/serviço (init userspace como supervisor real, não só sequência kernel).
4. Adicionar espera/wake IPC e preempção por temporizador, mantendo a rede responsiva.
5. Avançar alocação dinâmica e recuperação de páginas por processo (issue #10).
6. Atualizar `ROADMAP.md`/`ISSUES.md` a cada validação; commitar e validar CI.

## Erros conhecidos / histórico
- Ver `fix.md` (CI SHA-256 checkout, pacote QEMU no Ubuntu 24.04+, bug de load address/jump table, remoção de co-author trailer).

## Histórico e publicação

- Versionar melhorias de código e documentação em commits focados, incluindo README e ROADMAP.
- Rodar as verificações aplicáveis antes de commitar e publicar os commits validados em `origin`. Registrar a revisão e o resultado no relato da entrega.
- Preservar os commits publicados. Em caso de regressão, vincular o issue e o commit de origem a um novo commit de correção ou reversão.
- GitHub Pages é proibido neste repositório: não habilitar o recurso nem adicionar actions/workflows para publicar por Pages. Distribuir por GitHub Releases e artifacts de CI.
