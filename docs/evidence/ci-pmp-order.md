# Ordem não determinística dos marcadores PMP em CI

## Falha observada

O run [49374401967](https://github.com/rsdenck/rdk-os/actions/runs/49374401967)
falhou no job `boot-test` usando QEMU 8.2.2. O kernel imprimiu
`RDK:USER:PMP:SYSCALL_DENY:OK` antes de `RDK:INIT:modo usuario OK`, mas ambos
ocorreram depois de `RDK:BOOT:OK`. São tarefas U-mode distintas e o scheduler
round-robin não garante que init imprima primeiro.

O teste verificava `init_line < pmp_deny`, uma relação não garantida pelo
contrato do scheduler. O kernel completou boot, isolamento PMP, IPC, três
reinícios supervisionados, duas exaustões e ficou em idle. Os contadores do
log eram `faults=15`, `restarts=3`, `attempt2=1`, `supervised=3` e
`exhausted=2`.

## Correção e validação

`test-boot.sh` agora exige `boot_line < pmp_deny < pmp_fault`, preservando a
ordem causal da prova de hardware sem supor qual processo U-mode agenda
primeiro. `./test-boot.sh 10` passou localmente. A CI completa passou em
[49377917568](https://github.com/rsdenck/rdk-os/actions/runs/49377917568),
incluindo o mesmo job de boot no runner QEMU 8.2.2.

## Artefatos

- [UART serial](ci-pmp-order/boot.log), SHA-256 `01f79b427b662c261b58be53cb6469cd29e0f26396b7be4847328902bd778ef9`.
- [QEMU stdout](ci-pmp-order/qemu.stdout.log) e [stderr](ci-pmp-order/qemu.stderr.log).
- Teste original: `./test-boot.sh 20` em Ubuntu 24.04, runner CI, QEMU 8.2.2.
