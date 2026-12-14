# M006, UDP concorrente em QEMU RV64

Data da execução: 14/12/2026. Kernel local com SHA-256
`2890a228efcd55a385da9c06d7b4e2f03d80a89b09ee376efaf12ccb1cab13e2`.
Ambiente host Linux, QEMU 7.2.22, guest RV64 com um hart e 256 MiB.

Comando reproduzível:

```bash
python3 scripts/test-network.py --udp-duration 3 --udp-clients 2 --udp-packets-per-client 4 --tcp-sessions 1 --tcp-bytes 1024 --serial-log /tmp/network-concurrent.uart
```

Resultado da carga concorrente UDP: enviados 8, recebidos 1, perdidos 7.
Cada pacote tinha 128 bytes e conteúdo exclusivo por emissor e sequência.
A resposta recebida foi comparada byte a byte. A regressão de TCP, IPv4,
DHCPv4, IPv6 link-local e xHCI passou na mesma execução. A carga sequencial
UDP recebeu 316 respostas em 3 segundos.

A [UART completa](network-load-concurrent.uart) preserva a saída do guest.
O resumo de perda foi emitido pelo harness no host.

## Análise técnica

O guest registra um único buffer de metadados de recepção UDP e o serviço
consome no máximo um pacote por chamada de `Echo::poll` em
`kernel/src/net/apps.rs`. O cenário controlado mostra perda quando dois
emissores enviam rajadas. Esta execução não identifica a causa isoladamente
entre fila limitada do guest, temporização do polling e encaminhamento UDP
do QEMU. Não representa desempenho em placa física.

## Próximo passo

Aumentar a fila UDP com limites explícitos, drenar pacotes em lotes limitados
por chamada e repetir o teste em diferentes taxas e durações. Medir enviados,
recebidos, perdidos e latência. A integração por interrupção permanece pendente.
