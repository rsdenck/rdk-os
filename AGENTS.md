# RDK OS - Contexto para agentes

## Estado atual (2026-12-08)
- **Marco atual:** M4 concluído e estável. M5 em andamento (base de capabilities no kernel OK; wiring de syscalls IPC no trap pendente/debug).
- **Branch:** `main` (remote `origin=https://github.com/rsdenck/rdk-os`)
- **Validação atual:** `./test-boot.sh 10` passa; log mostra `RDK:M5:CAP:OK`, `RDK:BOOT:OK`, `RDK:INIT:modo usuario OK`, `RDK:PROC:exit`.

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

## Bloqueio conhecido (M5 syscall wiring)
- Ao mover o despacho de syscall para função separada que chama `ipc/proc`, o boot quebra com `cause=0x2 illegal instruction` e `tf=0x800021e0` (deveria ser `0x802021e0`) / instrução zerada em `.text` (`epc=0x80200062`, `insn=0x00000000`).
- Indica corrupção por ponteiro/endereço errado no caminho de trap (possível truncamento/offset de endereço ou save em frame pointer incorreto). Depurar com QEMU `-s -S` + GDB, inspecionando `mscratch`/`a0` no `trap_vector`.
