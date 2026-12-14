# M006, carga de rede em QEMU RV64

Data da execução: 14/12/2026. Ambiente: host Linux com QEMU, guest RDK OS RV64,
rede em QEMU user networking e serviço echo do kernel. Comando reproduzível:

```bash
python3 scripts/test-network.py --udp-duration 30 --tcp-sessions 4 --tcp-bytes 32768 --serial-log /tmp/network-soak.uart
```

Resultado observado: 2.973 respostas UDP em 30 segundos, 2.081.859 bytes,
sem timeout e com conteúdo idêntico ao enviado. RTT medido no host, incluindo
QEMU user networking, p50 10,02 ms e p95 10,14 ms. Quatro sessões TCP
simultâneas transferiram 131.072 bytes, conferidos byte a byte. DHCPv4,
polling pelo timer, descoberta de vizinhos IPv6 link-local, UDP IPv6 e
detecção xHCI também passaram.

A UART integral está em [network-soak-30s.uart](network-soak-30s.uart).
O teste serializa cada datagrama, então essa medição não caracteriza vazão
máxima, concorrência de múltiplos emissores UDP, perda sob saturação, jitter
ou latência em hardware físico. A integração por interrupção VirtIO permanece
pendente.
