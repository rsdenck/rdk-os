# Recuperação segura do VirtIO Block

## Alteração

O driver agora captura a feature FLUSH negociada e rejeita esse pedido antes
de publicar descritores DMA quando o dispositivo não oferece a feature. Após
reset confirmado, a capacidade é relida usando ConfigGeneration antes de a
fila ser recriada. Se a leitura não for estável ou indicar capacidade zero,
o driver permanece offline.

## Validação local

- Ambiente: QEMU RV64 virt, QEMU 7.2.22, 256 MiB, disco raw temporário de 4 MiB.
- Base de código: `889c077`; SHA-256 de `kernel/src/drivers/virtio_block.rs` após a alteração: `3b74be010cf5e8d6d6a1b2d173035c8230a15259b9007b40bcf22bd42570ffde`.
- Suíte: `RDK_STORAGE_RECOVERY_SELFTEST=1 ./build.sh` e `python3 scripts/test-storage-recovery.py --output-dir /tmp/recovery-proof-refresh`.
- Resultado: `RDK:STORAGE:RECOVERY:SUITE:OK`, incluindo resets confirmados, completions inválidas, timeout de escrita e flush sem replay, limite de recuperação e reset recusado.
- Regressão: `./build.sh` e `./test-boot.sh 10` passaram com `RDK:BOOT:OK` e `RDK:M006:IDLE:OK`.
- Hash do kernel normal: `fdc0c4211795c353da887291d8b7a89acfa468d34ce234ca221061c6fe3b600b`.
- Artefatos completos: [UART](storage-recovery-refresh/recovery-suite.uart), [comando](storage-recovery-refresh/recovery-suite.command.txt), [hash do kernel de teste](storage-recovery-refresh/kernel.sha256) e [versão do QEMU](storage-recovery-refresh/qemu-version.txt).

## Limitações

A suíte usa QEMU com FLUSH disponível. Não injeta configuração sem essa
feature, não muda a capacidade durante reset e não comprova hotplug. A recusa
pré-DMA e a nova leitura da capacidade precisam de testes de dispositivo
dedicados antes de considerar esses casos concluídos. O driver ainda usa
polling, um hart e memória DMA identity-mapped. IRQ, SMP e hardware físico
continuam pendentes no issue #14.

A CI do código foi aprovada para `7c6fe28` em [49366624600](https://github.com/rsdenck/rdk-os/actions/runs/49366624600). Este relatório foi registrado em commit documental posterior.
