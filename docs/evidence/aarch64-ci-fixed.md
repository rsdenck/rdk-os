# Correção da CI AArch64

Código validado: 0ba7a97. Run [49152147736](https://github.com/rsdenck/rdk-os/actions/runs/49152147736).
Todos os jobs passaram: aarch64-early-boot, rust-tests, boot-test e aurora-host.
Release ignorada conforme condição de tag; a dependência AArch64 foi adicionada.

Falha anterior: run 49151879726, QEMU 8.2.2 encerrou antes do kernel porque a
interface padrão exigia efi-virtio.rom, ausente no runner sem pacotes extras.
A prova não usa rede. Correção: -nic none; saída prematura agora informa status
mais saída de diagnóstico e preserva exit-status.txt. Falha original em
aarch64-ci-failure/, prova corrigida em [aarch64-ci-fixed](aarch64-ci-fixed/).

Reprodução: python3 scripts/test-aarch64-boot.py --output-dir /tmp/aarch64-proof.
UART do runner contém RDK:AARCH64:EARLY_BOOT:OK; timeout é esperado porque o
boot estaciona em WFE após emitir o marcador. Instalação e port completo não
fazem parte desta prova. Issue #22 encerrado após a execução completa verde.
