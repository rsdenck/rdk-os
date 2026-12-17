# M006, soak de rede e amostragem de CPU do QEMU

- Marco / tarefa: M006, carga de rede sustentada e medição de CPU do processo QEMU
- Estado: Prova local e CI no guest QEMU RV64 aprovados
- Escopo e dependências: VirtIO Net, polling CLINT, scheduler e harness `scripts/test-network.py`
- Commit completo testado: `b2df0a1`
- CI: run `49961844999` passou em RV64, AArch64, Aurora host e testes Rust
- Data da execução: 2026-12-16
- Ambiente: guest `rdk-kernel` em QEMU RV64 `virt`, host Linux
- Plataforma, versões, configuração e artefatos: QEMU 7.2.22, 256 MiB, um hart; kernel SHA-256 `2aac582bdcb4a2ce4b46e8671f5209a4024774745f3fd6dd9cb27dda9d60cf66`; UART com finais de linha normalizados para LF, SHA-256 `dc9b47e6656c6690e71c7fa6e65d22b8e54f411fc149e58691c98af35bbe1ab7`
- Serviços reais utilizados e mocks existentes: stack de rede do guest e VirtIO Net; rede user-mode do QEMU no host

## Prova de conceito funcional

O harness lê os ticks de usuário e sistema do processo QEMU em `/proc/<pid>/stat`
antes e depois do teste UDP contínuo. A amostra é normalizada pelo clock do host
e pelo tempo decorrido. Isso mede o custo de CPU do processo QEMU no host. Não é
uma leitura de CPU do guest nem uma medição isolada do kernel.

| Critério de aceite | Resultado esperado | Resultado observado | Evidência preservada | Aprovado? |
|---|---|---|---|---|
| Tráfego UDP sustentado | Operação sem erro por 60 segundos | 176.144 respostas, 123.388.896 bytes; RTT p50 0,22 ms e p95 0,39 ms | `network-soak-cpu/network-soak.uart`, `results.txt` | Sim |
| Amostragem de CPU do QEMU | Medir ticks do processo no intervalo UDP | 74,37% de CPU do processo QEMU durante 60,04 s | `results.txt`, `kernel.sha256`, `qemu-version.txt` | Sim |
| Concorrência UDP | 8 clientes, 128 datagramas cada, sem perdas | 1.024 enviados, 1.024 recebidos, 0 perdas; p95 258,04 ms | `network-soak.uart`, `results.txt` | Sim |
| TCP concorrente | Quatro sessões com payload íntegro | Quatro sessões, 131.072 bytes verificados | saída do harness em `results.txt` | Sim |
| Regressão de rede | Suite IPv4, IPv6 e xHCI indicada pelo harness passa | `RDK:NET:TEST:OK` | `network-soak.uart`, `results.txt` | Sim |

Comando de reprodução:

```text
python3 scripts/test-network.py --udp-duration 60 --udp-clients 8 --udp-packets-per-client 128 --udp-concurrent-timeout 30 --tcp-sessions 4 --tcp-bytes 32768 --serial-log /tmp/m006-network-soak-60s.uart
```

## Falhas, segurança e recuperação

O harness falha se o guest não responder, se UDP retornar conteúdo diferente,
se faltar resposta concorrente, ou se TCP não devolver conteúdo idêntico. A
medição de CPU usa apenas o PID QEMU que iniciou o guest. Nenhuma escrita em
disco ou operação externa é feita por esta prova.

## Limitações e decisão

- Esta execução caracteriza uma carga de 60 segundos e a CPU do processo QEMU no host. Não prova CPU guest isolada, throughput máximo, perda em envio aberto, soak prolongado, tempestade de IRQ, wait/wake de rede por evento, SMP, outros controladores nem hardware físico.
- O teste mede UDP request/response sequencial durante o intervalo principal e uma rajada concorrente separada. Os 74,37% não são uma métrica comparável a CPU guest nem a hardware real.
- Issue #13 e M006 permanecem abertos. O CI repetiu esta amostra e preservou a saída do harness e a UART no artefato `idle-proof` do run `49961844999`.
- Decisão: subentrega validada localmente, sem declarar conclusão do issue.
