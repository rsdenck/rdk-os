# M006: transporte DMA e persistência VirtIO Block

Código testado: 2211864e49619c982c2252a14926c0b512c15ca1ce04bdd4dc843aaa5445dd64.
Ambiente: guest rdk-kernel RV64, QEMU virt 256 MiB, disco raw descartável 4 MiB,
cache writeback. Metadados, hashes, comandos e UART preservados em [block-io](block-io/).

Reprodução: `RDK_BLOCK_SELFTEST=1 ./build.sh` e
`python3 scripts/test-block-io.py --output-dir /tmp/rdk-io-proof`.
Restaurar o build comum com `./build.sh`. Não usar a imagem de selftest em produção.
A feature de teste e a assinatura no setor zero limitam a escrita ao disco de prova.

| Critério | Resultado observado |
|---|---|
| DMA: cadeia header/data/status, fences e conclusão | 20 ciclos completos, com reutilização de ring |
| Leitura/escrita de setor | Conteúdo exato conferido pelo guest e pelo host |
| Flush negociado | Cada escrita concluída seguida de flush bem-sucedido |
| Persistência | QEMU encerrado após flush; novo guest recuperou setor idêntico |
| Somente leitura | Escrita recusada antes de publicar descritor |
| Limite do disco | Setor igual à capacidade recusado |
| Regressão | 7 testes unitários e boot normal QEMU passaram |

Falha encontrada durante desenvolvimento: guarda de 17 bytes comparada com
slice de 16 bytes rejeitava o disco de teste. Corrigida antes desta revisão.

Limitações: transporte síncrono no boot, uma requisição de 512 bytes em voo,
DMA físico no único hart; sem API userspace, IRQ de conclusão ou VFS.
Timeout deixa a instância indisponível e conserva buffers estáticos; recuperação,
configuração malformada e DMA hostil ainda exigem injeção de falhas. A prova
não demonstra durabilidade diante de perda de energia do host físico.
CI desta revisão será executada; M006 e issue #14 permanecem abertos para
integração em runtime, carga concorrente e tratamento de falhas.
