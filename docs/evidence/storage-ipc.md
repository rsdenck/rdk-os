# Serviço IPC de leitura: prova no guest

Código testado: 492d78131989bf2c85e8b706e7e70454b899c4764a09b7e6decab30e351e2fe6. Data: 2026-12-13.
Ambiente: QEMU RV64 virt 256 MiB, rdk-kernel M-mode e cliente em U-mode.
Hash do kernel e versão do QEMU preservados em [storage-ipc](storage-ipc/).

Reprodução: `./build.sh`, `cargo test --locked -p rdk-kernel`,
`./test-boot.sh 20`,
`python3 scripts/test-block-discovery.py --output-dir /tmp/rdk-storage-proof`.
O teste cria/remove disco raw descartável de 4 MiB; comandos e UART por cenário
estão preservados junto ao hash. Não depende de serviços externos ou mocks.

| Critério | Observado |
|---|---|
| Pedido de escrita com capability Read | U-mode confirmou resposta de negação |
| Pedido de leitura com disco moderno | U-mode confirmou resposta IPC de 81 bytes após DMA |
| Ausência de disco | Resposta indisponível e boot preservado |
| VirtIO legado | Transporte recusado e boot preservado |
| Regressões | 9 testes Rust e suíte boot passaram |

A leitura de dados é demonstrada pelo caminho driver→resposta em U-mode;
o conteúdo dos 64 bytes ainda não é comparado com um padrão independente
nesta prova. Parser/limites/direitos cobertos também pelos testes unitários.
Escrita/flush por IPC, sessões dinâmicas, IRQ, concorrência e recuperação de
falha de dispositivo permanecem pendentes; ver [contrato](../storage-ipc.md).
CI desta revisão pendente de confirmação. Esta entrega não conclui M006.
