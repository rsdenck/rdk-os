# RDK OS - Contexto para agentes

## Estado atual (2026-12-10)
- **Marco atual:** M004 concluído; M005 em andamento. IPC com fila limitada por endpoint, isolamento PMP, IDs monotônicos e uma recuperação autorizada pelo init userspace passaram em QEMU. O init permanece ativo após o restart; política de falhas repetidas, múltiplos serviços e delegação/revogação de capabilities faltam.
- **Branch:** `main` (remote `origin=https://github.com/rsdenck/rdk-os`)
- **Validação local:** `./build.sh` e `./test-boot.sh 15` passam.
- **CI:** GitHub Actions `RDK OS - CI/CD` verde no `main` para `6d03aab` (run `48619925538`): testes Rust, boot/rede/drivers e Aurora host instalado.

## O que funciona
- Boot bare metal RISC-V 64-bit no QEMU virt (`-machine virt -cpu rv64 -bios none -kernel kernel.bin`).
- Marcador de sucesso: `RDK:BOOT:OK`.
- M3: bump allocator + estruturas Sv39 (`kernel/src/mem.rs`, `kernel/src/paging.rs`).
- M4: `TrapFrame`/processos/handles (`kernel/src/proc.rs`), trap vector M-mode (`kernel/src/start.S`), init usuário (`kernel/src/init.S`/`init_bin.rs`) executa `write` e `exit` via `ecall`.
- M5 (base): `kernel/src/ipc.rs` com endpoints, ring buffer de até quatro mensagens por endpoint e validação por direitos; provas `RDK:M5:CAP:OK`, `RDK:M5:IPC:OK`, `RDK:M5:CAP:DENY:OK`, `RDK:M5:IPC:QUEUE:OK`.
- M5 (syscalls): `endpoint_create/send/recv` (10/11/12) e `service_restart` (13); operações IPC validam handle/direito e faixa de memória. Restart exige o PID supervisor registrado e um fault pendente.
- M5 (supervisão): `kernel/src/service.rs` envia eventos IPC tipados ao init; kind 1 permite decisão de restart e kind 2 informa orçamento esgotado. QEMU confirma PID novo, handles/endpoints restaurados, segunda falha reportada e ausência de restart ilimitado; o init segue ativo.
- M5 (fluxo usuário): UART prova negação da syscall de restart a cliente não supervisor e ping/pong após o serviço supervisionado ser reconstruído.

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
- **PMP** é reprogramado por processo em `user_mem.rs` com TOR: código RX, stack RW e demais regiões negadas em U-mode. O kernel M-mode continua com acesso físico amplo.
- O linker mantém ELF LOAD RX, R e RW em segmentos separados; `build.sh` rejeita LOAD RWX ou a ausência de qualquer classe. `_start` zera o BSS antes de usar a stack. QEMU não aplica flags ELF às páginas; validar permissões efetivas em um loader que as imponha ainda falta.
- **Endereço de carga (CRÍTICO):** QEMU `-bios none -kernel kernel.bin` (raw) carrega em `0x80000000`. O `linker.x` deve usar `0x80000000`. Se linkar em `0x80200000`, código PC-relativo pode "funcionar" mas jump tables/endereços absolutos quebram (sintoma: `illegal instruction`, `epc`/ponteiros com offset errado).
- Init de usuário é blob PC-relativo copiado para `0x80400000` (`USER_INIT_ADDR`), stack em `0x80410000`.
- `TrapFrame` mantém nomes `sepc/sstatus/stval/scause` por compat, mas carregam valores M-mode.

## Próximos passos (M005)
1. Projetar política com backoff e supervisionar pelo menos dois serviços simultaneamente.
2. Implementar `grant/revoke` de capabilities e provas autorizadas/negadas em userspace.
3. Adicionar espera/wake IPC e preempção por temporizador, mantendo a rede responsiva.
4. Avançar alocação dinâmica e recuperação de páginas por processo (issue #10).
5. Atualizar `ROADMAP.md`/`ISSUES.md` a cada validação; commitar e validar CI.

## Erros conhecidos / histórico
- Ver `fix.md` (CI SHA-256 checkout, pacote QEMU no Ubuntu 24.04+, bug de load address/jump table, remoção de co-author trailer).

## Histórico e publicação

- Versionar melhorias de código e documentação em commits focados, incluindo README e ROADMAP.
- Rodar as verificações aplicáveis antes de commitar e publicar os commits validados em `origin`. Registrar a revisão e o resultado no relato da entrega.
- Preservar os commits publicados. Em caso de regressão, vincular o issue e o commit de origem a um novo commit de correção ou reversão.
- GitHub Pages é proibido neste repositório: não habilitar o recurso nem adicionar actions/workflows para publicar por Pages. Distribuir por GitHub Releases e artifacts de CI.
