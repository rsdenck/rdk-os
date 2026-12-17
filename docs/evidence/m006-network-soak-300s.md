# M006, soak UDP de cinco minutos

- Marco / tarefa: M006, carga sustentada de rede e concorrência
- Estado: prova local aprovada no guest QEMU RV64
- Escopo e dependências: VirtIO Net, polling CLINT, scheduler e harness `scripts/test-network.py`
- Commit completo testado: `67f151b`; CI completa aprovada no run `49968003889`
- Data da execução: 2026-12-17
- Ambiente: guest `rdk-kernel` em QEMU RV64 `virt`, host Linux no PVE
- Plataforma, versões, configuração e artefatos: QEMU 7.2.22, kernel SHA-256 `aa8bbd08e5dfb39e24a7c4161d782020b78356af5dbbb47b30b9fdb72dd0d01c`, UART normalizada para LF com SHA-256 `cd043e7ec3e74ca50fa46f69afca471768a54cb97124c39bed79b3c018002df3`; preservada em `m006-network-soak-300s/network-soak.uart`
- Serviços reais utilizados e mocks existentes: stack de rede do guest e VirtIO Net; rede user-mode do QEMU no host

## Prova de conceito funcional

O teste manteve tráfego UDP request/response por 300 segundos, seguido por
1.024 datagramas concorrentes em oito clientes e quatro sessões TCP. Os bytes
de cada resposta foram comparados com a requisição. A medição de CPU é do
processo QEMU no host, não da CPU guest.

| Critério de aceite | Resultado esperado | Resultado observado | Evidência preservada | Aprovado? |
|---|---|---|---|---|
| UDP sustentado | Sem erro durante 300 segundos | 870.993 respostas, 610.128.729 bytes; RTT p50 0,22 ms e p95 0,40 ms | UART e saída reproduzida abaixo | Sim |
| CPU do processo QEMU | Amostra de ticks durante o período UDP | 74,08% em 300,28 s | Saída do harness | Sim |
| Concorrência UDP | Oito clientes, sem perdas | 1.024 enviados, 1.024 recebidos, 0 perdas; p95 258,32 ms | Saída do harness | Sim |
| Concorrência TCP | Quatro sessões com integridade | 131.072 bytes verificados | Saída do harness | Sim |
| Regressão IPv4, IPv6 e xHCI | Suíte termina com marcador de sucesso | `RDK:NET:TEST:OK` | UART e saída do harness | Sim |

Reprodução:

```text
python3 scripts/test-network.py --udp-duration 300 --udp-clients 8 --udp-packets-per-client 128 --udp-concurrent-timeout 30 --tcp-sessions 4 --tcp-bytes 32768 --serial-log docs/evidence/m006-network-soak-300s/network-soak.uart
```

Saída resumida:

```text
RDK:NET:LOAD:UDP packets=870993 bytes=610128729 host_rtt_ms_p50=0.22 host_rtt_ms_p95=0.40
RDK:NET:SOAK:CPU duration_s=300.28 qemu_host_cpu_pct=74.08
RDK:NET:LOAD:UDP_CONCURRENT clients=8 sent=1024 received=1024 lost=0 bytes_sent=131072 host_rtt_ms_p95=258.32
RDK:NET:LOAD:TCP sessions=4 bytes=131072
RDK:NET:TEST:OK: rede no escalonador, DHCPv4, TCP e UDP em IPv4, NDP e UDP em IPv6 link-local, PCIe/xHCI
```

## Falhas, segurança e recuperação

O harness interrompe a prova em timeout, resposta UDP incorreta, perda de
datagrama concorrente, conteúdo TCP divergente ou falha de regressão. O teste
usa portas locais efêmeras e não escreve em disco do guest. O processo QEMU foi
encerrado pelo harness após os critérios passarem.

## Limitações e decisão

- A amostra cobre cinco minutos em QEMU de um hart. Não prova disponibilidade prolongada, CPU guest isolada, IRQ storm, IRQ espúria, hotplug, SMP, outros controladores nem hardware físico.
- A CPU observada é a do processo QEMU no host e não pode ser interpretada como utilização do kernel guest.
- O issue #13 e o M006 permanecem abertos. Wait/wake por evento de rede e homologação PVE seguem pendentes.
- Decisão: soak prolongado validado para esta configuração, sem declarar o issue ou marco concluído.
