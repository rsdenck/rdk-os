# Entrada inicial AArch64

Código testado: e6b1947f1abb964c7f44aa41fb93556c45fb9bde8fd6c7fa2d600646964a0f28. Ambiente: QEMU AArch64 virt, CPU cortex-a72, 256 MiB.
Comandos, versão QEMU, hash ELF e UART preservados em [aarch64-early-boot](aarch64-early-boot/).
Reprodução: `python3 scripts/test-aarch64-boot.py --output-dir /tmp/aarch64-proof`.
Dependências: binutils-aarch64-linux-gnu e qemu-system-arm. O teste gera ELF
local, executa por 5 segundos e verifica RDK:AARCH64:EARLY_BOOT:OK.

Observado: entrada no primeiro hart, stack configurada, BSS zerado e probe
verificado, emissão serial PL011. ELF com segmentos RX e RW separados.
Interrupções permanecem mascaradas; outros harts estacionam. Não há acesso a
discos ou rede, instalação, processos, Rust compartilhado, traps ou GUI.
Essa PoC não constitui um kernel AArch64 completo nem suporte Intel/AMD.
O kernel RV64 existente não foi modificado por esta entrada experimental.
CI dedicada aprovada após correção `0ba7a97`; ver aarch64-ci-fixed.md. A política de
arquiteturas consta no ROADMAP.md e exige evidências independentes por alvo.
