# Arena de heap limitada por processo

- Marco / tarefa: M006, crescimento e redução da arena de heap do processo.
- Estado: PoC integrada validada em QEMU RV64.
- Escopo e dependências: syscall de crescimento e redução dentro da região
  física fixa já atribuída ao processo. Não implementa alocador físico geral,
  paginação virtual ou empréstimo de páginas entre processos.
- Commit completo testado: `8e1b24e93629cc81f74f6fd9c31edf46cf4b1fcf9358fc916ab855577f65e094`.
- Data da execução: 2026-12-14.
- Ambiente: host Linux executando rdk-kernel no guest QEMU 7.2.22 RV64 virt, 256 MiB,
  um hart. Rede e armazenamento foram exercitados em execuções separadas.
- Serviços reais utilizados e mocks existentes: kernel, PMP, traps, UART,
  escalonador, rede e VirtIO Block do QEMU. Nenhum serviço gráfico.

## Prova de conceito funcional

O processo CLI solicita duas páginas, verifica que todos os bytes começam em
zero, escreve na primeira página e em cada byte da segunda, reduz uma página, verifica que a primeira
continua preservada, solicita uma página novamente e confirma a reutilização
zerada da cauda. O pedido acima do limite é recusado. Dois processos de prova
tentam ler heap liberado e executar código no heap. O guest contém ambos os
faults pelo PMP e continua o boot.

Reprodução no repositório:

```sh
./build.sh
LOG_FILE=/tmp/m006-heap-boot.log ./test-boot.sh 10
cargo test --locked -p rdk-kernel
python3 scripts/test-network.py --udp-duration 3 --tcp-sessions 4 --tcp-bytes 4096 --serial-log /tmp/m006-heap-network.log
RDK_STORAGE_SELFTEST=1 ./build.sh
python3 scripts/test-storage-ipc.py --output-dir /tmp/m006-heap-storage
./build.sh
```

Resultado observado: build RV64 passou, boot QEMU passou, 11 testes Rust
passaram, rede passou com 303 respostas UDP e quatro sessões TCP, armazenamento
descartável passou em escrita, flush, leitura e reinício. A suíte do boot
observou `RDK:M006:HEAP:U:OK`, o fault de leitura em `0x80732000` e o fault de
execução em `0x80742000`.

| Critério de aceite | Resultado observado | Evidência | Aprovado? |
|---|---|---|---|
| Crescer, zerar, reduzir e reutilizar páginas no U-mode | Marcador `RDK:M006:HEAP:U:OK` | [UART do boot](process-heap/boot.uart) | Sim para arena limitada |
| Recusar acesso após redução | Fault PMP de leitura no endereço `0x80732000` | [UART do boot](process-heap/boot.uart) | Sim |
| Manter heap não executável | Fault PMP de instrução no endereço `0x80742000` | [UART do boot](process-heap/boot.uart) | Sim |
| Manter regressão de rede | 303 respostas UDP e quatro sessões TCP | [UART da rede](process-heap/network.uart) | Sim |
| Manter regressão de armazenamento | Escrita, flush, leitura e reinício em disco temporário | [Escrita](process-heap/storage.uart) e [reinício](process-heap/restart.uart) | Sim |

## Falhas, segurança e recuperação

Tamanho zero, overflow, pedido acima do máximo e redução acima do heap atual
retornam erro. A arena tem nove páginas máximas, uma página de guarda antes da
stack e uma página de guarda depois da imagem RX. Crescimento e redução limpam
memória antes de alterar os direitos PMP. Encerramento limpa a região do
processo e foi exercitado no selftest do kernel. O boot provou que endereços
removidos e heap não executável são rejeitados por hardware.

## Limitações e decisão

- Esta implementação reserva páginas dentro de um intervalo físico fixo.
- Não devolve páginas a um alocador global e não as atribui a outro processo.
- O kernel usa M-mode e PMP em QEMU RV64, sem paginação virtual ativa.
- O script de boot também exige o marcador de limpeza na saída.
- Issue #10 permanece aberto para alocação geral e recuperação entre processos.
- M006 permanece aberto.

SHA-256 das imagens e logs UART normalizados para LF. O script de armazenamento remove o disco descartável ao sair.

```text
458f43626b59bc73baefdf751751a1de6683ae4f6a425636a37b6601331c172f  kernel.bin
679a814bbbbd9139dbfaec782b11feb059674da2a6a0cb60c70b5765aa322e94  storage-selftest.bin
94f0a5c504fbed7654bf1b5cdab284c54ce70783c8d41fb757561780513b8c41  boot.uart
e63a6fc62e2b26bc3d8c6efcbf183024c5b3769a30120db9a69fcca86a778de2  network.uart
d2b800ea749074dc1ce8c735e44aa85fe1b98a3b7b8bcb7037e94566ed8f9e63  storage.uart
d2b800ea749074dc1ce8c735e44aa85fe1b98a3b7b8bcb7037e94566ed8f9e63  restart.uart
```
