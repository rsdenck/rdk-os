# RDK OS - Contexto para agentes

## Estado atual (2026-12-08)
- **Marco atual:** M4 concluído (init em modo usuário + syscalls write/exit funcionando). M5 pendente.
- **Branch:** `main` (remote `origin=https://github.com/rsdenck/rdk-os`)
- **Último commit relevante:** `6ab12a0 M4: init em modo usuário com syscall write/exit funcionando`

## O que funciona
- Boot bare metal RISC-V 64-bit no QEMU virt (`-machine virt -cpu rv64 -bios none -kernel kernel.bin`).
- Marca de sucesso: `RDK:BOOT:OK` (emitida antes de entrar no init de usuário).
- M3: bump allocator + estruturas Sv39 (`kernel/src/mem.rs`, `kernel/src/paging.rs`).
- M4: `TrapFrame`/tabela de processos/handles (`kernel/src/proc.rs`), vetor de trap em M-mode (`kernel/src/start.S`), init usuário embutido (`kernel/src/init_bin.rs` gerado de `init.S`) executa `write` e `exit` via `ecall`.
- IPC (base M5): `kernel/src/ipc.rs` tem endpoints/erros/lookup; syscalls IPC ainda não estão ligadas ao trap handler.

## Comandos
- Build: `./build.sh` (produz `kernel.bin`)
- Teste de boot: `./test-boot.sh 15` (verifica `RDK:BOOT:OK` no `boot.log`)
- Log serial: `boot.log`

## Decisões/armadilhas importantes
- **M-mode somente** (sem OpenSBI/SBI). CSRs de trap devem ser M-mode: `mepc/mcause/mtval/mstatus` (não `sepc/scause/stval/sstatus`).
- `mtvec` aponta para `trap_vector` em `kernel/src/start.S`; `trap_vector` salva em `TrapFrame` e chama `trap_handler(tf_ptr) -> tf_ptr`.
- `mscratch` guarda o ponteiro do `TrapFrame` do processo atual; `0` significa trap vindo do kernel.
- `context_restore` configura `mscratch`, restaura `mepc/mstatus` e faz `mret`. Para entrar em U-mode: `mstatus = MPIE(0x80) | MPP=0`.
- **PMP** precisa permitir U-mode: `setup_pmp_allow_all()` em `main.rs` (NAPOT RWX). Sem isso, fetch/acesso em U-mode falha.
- Init de usuário é blob PC-relativo copiado para `0x80400000` (`USER_INIT_ADDR`), stack em `0x80410000`.
- `TrapFrame` mantém nomes de campos `sepc/sstatus/stval/scause` por compatibilidade, mas carregam valores M-mode.

## Próximos passos (M5)
1. Ligar syscalls IPC: `endpoint_create`, `send`, `recv` (e depois `grant`/`revoke`) com checagem de capabilities/handles em `proc.rs`.
2. Implementar fila de mensagens por endpoint e bloqueio/wake simples (ou erro `NoMessages` no início).
3. Criar processo/serviço de usuário mínimo (ou segundo init) para demonstrar IPC autorizado vs recusado.
4. Supervisionamento pelo init: detectar falha/exit de serviço e reiniciar.
5. Atualizar `ROADMAP.md` e commitar/push/tag quando o marco fechar.
