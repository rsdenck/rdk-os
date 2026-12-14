# Experimento de orçamento de egress UDP

- Marco / tarefa: M006, investigação da latência concorrente do issue #13
- Estado: Experimento concluído sem melhoria mensurável
- Ambiente: guest rdk-kernel em QEMU RV64, host Linux
- QEMU: 7.2.22
- Perfil: kernel normal, sem spin-stress, três segundos de carga UDP, quatro sessões TCP de 32 KiB
- Kernel experimental SHA-256: `8d0af2692b8329833c36a30e0846c0dab0fe44a41c09654cbda8a246bf5bf231`
- Alteração experimental: até oito chamadas `poll_egress` por poll, encerrando quando smoltcp retorna `PollResult::None`
- UARTs preservadas: [1 emissor](network-egress-budget/m006-egress-1x32.uart), [4 emissores](network-egress-budget/m006-egress-4x32.uart)

## Reprodução

```bash
./build.sh
python3 scripts/test-network.py --udp-duration 3 --tcp-sessions 4 --tcp-bytes 32768 --udp-packets-per-client 32 --udp-clients 1 --serial-log /tmp/m006-egress-1x32.uart
python3 scripts/test-network.py --udp-duration 3 --tcp-sessions 4 --tcp-bytes 32768 --udp-packets-per-client 32 --udp-clients 4 --serial-log /tmp/m006-egress-4x32.uart
```

Os testes usaram a implementação experimental. A alteração foi revertida após
a comparação porque não reduziu a latência. Para repetir o experimento, aplicar
temporariamente o orçamento descrito acima antes do build.

| Emissores | Respostas | Perdas | RTT p95 baseline | RTT p95 experimento |
|---:|---:|---:|---:|---:|
| 1 | 32 de 32 | 0 | 248,58 ms | 248,85 ms |
| 4 | 128 de 128 | 0 | 1166,98 ms | 1166,45 ms |

Os dois perfis também passaram TCP com quatro sessões e 131072 bytes agregados,
DHCPv4, TCP/UDP IPv4, NDP/UDP IPv6 link-local e PCIe/xHCI. Não foi executado o
perfil de dois emissores nesta comparação. O resultado descarta a hipótese de
que repetir `poll_egress` seja suficiente para reduzir a latência medida.

## Limitações e decisão

- A métrica RTT inclui host, QEMU e rede de usuário; não isola o custo interno
  do kernel.
- Não prova qual camada serializa as respostas. O caminho TX single-flight e
  a fila de resposta da aplicação ainda precisam de instrumentação causal.
- A alteração experimental não foi mantida no kernel.
- O issue #13 permanece aberto para instrumentação, soak, saturação, IRQs e
  investigação da latência.
