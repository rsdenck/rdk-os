# Armazenamento assíncrono: concorrência e timeout

Código testado: 5845fa117f02d0db74c0a6a8f65608315e325d986867e96f2990d6c656707272. Data: 2026-12-13.
Ambiente: guest rdk-kernel RV64, QEMU virt 256 MiB, dois processos U-mode,
disco raw descartável 4 MiB com cache writeback. Comandos, UART, hash da imagem
e versão do QEMU preservados em [storage-async](storage-async/).

Reprodução: `RDK_STORAGE_SELFTEST=1 ./build.sh` e
`python3 scripts/test-storage-ipc.py --output-dir /tmp/rdk-async-proof`.
Restaurar build normal com `./build.sh`. Script provisiona e remove o disco.

| Critério | Resultado observado |
|---|---|
| Envio assíncrono | Send aceita sem executar DMA; cliente bloqueia em recv até conclusão |
| Concorrência | Cliente principal completa leitura/escrita/flush; peer conclui 40 leituras |
| Contrapressão | Peer envia novo pedido antes de consumir resposta e recebe QueueFull |
| Progresso do kernel | Timer preemptivo e init supervisor continuam durante a execução |
| Timeout injetado | Conclusão de uma leitura retida por 2 segundos, erro entregue sem replay |
| Recuperação | Reset confirmado, marcador RECOVERED e novas leituras concluídas |
| Persistência | Padrão integral conferido no host e no novo guest antes de nova escrita |
| Regressões | 9 testes Rust, boot normal, descoberta absent/modern/legacy e prova DMA antiga passaram |

A injeção retém a observação de uma conclusão DMA de leitura na imagem de teste;
não emula todos os modos de falha de hardware. O script exige RECOVERED,
PEER:CONCURRENT:OK e RW:FLUSH:OK em ambos os boots.

Uma requisição DMA por vez; concorrência é multiplexada com seleção circular
entre até quatro sessões fixas. Montagens de escrita são privadas por sessão.
Reset apaga todas as montagens parciais; escrita/flush incertos recebem status 8
e não são repetidos. Após três tentativas de recuperação ou reset recusado,
serviço fica offline. Esses dois caminhos finais, revogação em voo e timeout
de escrita ainda precisam de injeções específicas. Sem IRQ VirtIO, hotplug,
SMP, sessões dinâmicas ou garantia de energia física. Não conclui M006 nem
permite declarar recuperação completa. CI desta revisão pendente.
