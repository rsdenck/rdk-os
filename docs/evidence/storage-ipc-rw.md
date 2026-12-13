# Leitura e escrita integral por IPC

Código testado: 4aef5a0eb592c71908b7f00952fd508670f2a39bd0552938611f3f4214a1b9d8. Data: 2026-12-13.
Ambiente: guest rdk-kernel QEMU RV64 virt, 256 MiB, disco raw descartável 4 MiB,
cache writeback. Hash, versão QEMU, comandos e UART: [storage-ipc-rw](storage-ipc-rw/).

Reprodução: `RDK_STORAGE_SELFTEST=1 ./build.sh` e
`python3 scripts/test-storage-ipc.py --output-dir /tmp/rdk-ipc-rw-proof`.
Restaurar build normal com `./build.sh`. Script provisiona assinatura e remove
disco temporário ao terminar. Não requer contas ou serviços externos.

| Critério | Resultado |
|---|---|
| Leitura/escrita integral | Oito fragmentos, 512 bytes comparados em U-mode |
| Conteúdo no disco | Host conferiu padrão byte a byte após flush e kill do QEMU |
| Reinício | Novo guest leu e comparou o padrão antes de nova escrita |
| Autorização | Capability Read recusou escrita; Write permitiu montagem/commit/flush |
| Montagem incompleta | Commit recusado, status 7 |
| Limite do disco | Setor 8192 em disco de 8192 setores recusado, status 5 |
| Formato inválido | Pedido de 3 bytes recusado, status 2 |
| Regressão | Nove testes Rust, build normal e boot QEMU passaram |

O marcador RW:FLUSH:OK só é emitido após comparação dos 512 bytes.
A assinatura do setor zero também foi preservada e conferida no host.
Uma primeira prova de bounds usou u64::MAX, classificado no caminho de
validação anterior ao dispositivo; foi substituída pelo primeiro setor fora
do disco real, mantendo o teste de overflow nos testes unitários de block.

Limitações: serviço síncrono, sessão fixa, sem IRQ/concorrência, VFS ou
recuperação de timeout. Leitura por fragmentos não garante snapshot. Não
comprova durabilidade diante de perda de energia física. CI pendente de
confirmação; M006 permanece aberto. Contrato: [storage-ipc](../storage-ipc.md).
