# Latência UDP conforme a concorrência

## Método

Foram executados três perfis com o mesmo `kernel.bin` normal, QEMU RV64
7.2.22, carga serializada de 3 s, quatro sessões TCP de 32 KiB e a prova
completa TCP/IPv4, NDP/UDP IPv6 link-local e PCIe/xHCI. Cada resposta UDP foi
validada. Não foi usado `spin-stress` nestas medições. As linhas de comando,
métricas completas e marcadores estão em [results.txt](network-latency/results.txt).

| Clientes | Enviados | Recebidos | Perdidos | RTT p95 do host |
|---:|---:|---:|---:|---:|
| 1 | 32 | 32 | 0 | 248,58 ms |
| 2 | 64 | 64 | 0 | 550,74 ms |
| 4 | 128 | 128 | 0 | 1166,98 ms |

Todos os comandos usaram os argumentos comuns `--udp-duration 3
--tcp-sessions 4 --tcp-bytes 32768 --udp-packets-per-client 32`, variando
`--udp-clients 1`, `2` e `4`. As UARTs da baseline final são [1x32](network-latency/network-final-baseline-1x32.uart),
[2x32](network-latency/network-final-baseline-2x32.uart) e
[4x32](network-latency/network-final-baseline-4x32.uart).

SHA-256: kernel `604af9a85d42947c9b835941471f2c67e7a65355853bff61e3eaa67c19ee84a2`,
`kernel/src/net/apps.rs` `a252813e651b3c90547e6d47808569b9a6f2af803204144e77796181b27c2445`,
`kernel/src/drivers/virtio_net.rs` `f0343307380b1c4706b5fd8959a31ea744e69e4e985ba2b2687d787c33a5eef6`,
`scripts/test-network.py` `89dd6c8aeae5cf571ff34014e2b0f39cd742f80dd0adbf24bad0861e6f452e95`.

## Experimento TX descartado

Foi compilada e testada uma variante local com slots TX `Free`, `Reserved` e
`InFlight`, completion ID validado e limite pelo tamanho da fila. Build,
`test-boot.sh 10` e rede 1x32, 2x32 e 4x32 passaram. RTT p95 foi 248,31 ms,
551,13 ms e 1166,37 ms, sem melhora mensurável sobre a implementação
baseline. Não houve prova de mais de um descritor TX simultaneamente em voo,
nem injeção de completion inválida. A alteração foi descartada para não
manter complexidade sem benefício demonstrado.

As saídas e UARTs do experimento estão preservadas em
[network-latency](network-latency/), com prefixo `network-tx-multi-`. A
inspeção local do smoltcp 0.12 mostrou que `udp::Socket::dispatch` retira um
datagrama por chamada e o runtime chama `poll_egress` uma vez por tick de
10 ms. Isso explica por que aumentar slots TX não altera essa carga. A causa
de latência continua no orçamento/poll do caminho UDP e precisa de uma mudança
medida no nível apropriado.

## Interpretação e limite

O RTT p95 aumenta com a quantidade total de respostas, apesar de nenhuma
perda. Isso é compatível com serialização de transmissões, mas o teste inclui
QEMU e o loopback do host, portanto não identifica sozinho a causa no guest.
A próxima validação deve medir a drenagem UDP por tick e testar diferentes
orçamentos de recepção, mantendo trabalho limitado. Qualquer mudança de
propriedade DMA deve validar ID, ocupação limitada e reuso apenas após
conclusão.
