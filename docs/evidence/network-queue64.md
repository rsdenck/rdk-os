# Carga concorrente UDP com fila de 64 pacotes

## Alteração

A fila de datagramas aguardando entrega foi ampliada de 32 para 64 pacotes.
O orçamento de recebimento e processamento por ciclo continua em 32, evitando
que a fila maior se transforme em um ciclo de processamento sem limite. O
teste agora exige todas as respostas da carga controlada.

## Validação

- Ambiente: QEMU RV64 virt, QEMU 7.2.22, guest iniciado com `RDK_SPIN_STRESS=1 ./build.sh`.
- Comando: `python3 scripts/test-network.py --serial-log /tmp/network-queue64-stress.uart --udp-duration 3 --tcp-sessions 4 --tcp-bytes 32768 --udp-clients 4 --udp-packets-per-client 32`.
- UDP serializado: 298 respostas em 3 s, 208159 bytes.
- UDP concorrente: 4 emissores, 128 enviados, 128 recebidos, 0 perdidos, RTT p95 de 1164,08 ms.
- TCP: 4 sessões simultâneas, 32768 bytes por sessão, 131072 bytes total.
- O teste também passou DHCPv4, TCP/UDP IPv4, NDP/UDP IPv6 link-local e PCIe/xHCI, emitindo `RDK:NET:TEST:OK`.
- SHA-256 do código em teste: `kernel/src/net/apps.rs` `a252813e651b3c90547e6d47808569b9a6f2af803204144e77796181b27c2445`; `scripts/test-network.py` `89dd6c8aeae5cf571ff34014e2b0f39cd742f80dd0adbf24bad0861e6f452e95`.
- UART: [network.uart](network-queue64/network.uart), SHA-256 `3ad612ddf7c5b41278e583e50a4a1aa086f960ca9bfd575618368f9b95008413`.
- Após a prova, `./build.sh` restaurou a imagem normal.

## Limitações

O resultado cobre uma carga controlada de 128 respostas, não um soak longo,
saturação aberta ou perda de IRQ. A fila 128 foi descartada por causar panic
no boot. O RTT p95 permanece alto e precisa de investigação. O agente executou
três repetições adicionais, todas com 128/128; esta evidência preserva uma
repetição independente sob spin-stress.
