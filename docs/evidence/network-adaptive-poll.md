# M006, polling adaptativo de rede sob backlog

Esta evidência registra a primeira política adaptativa. O orçamento resistente
a IRQs contínuas foi validado depois em
[`m006-network-poll-budget.md`](m006-network-poll-budget.md).

- Marco / tarefa: M006, redução de latência UDP sob spin stress
- Estado: Validado localmente em QEMU e no CI
- Escopo e dependências: escalonador CLINT, fila UDP, VirtIO Net e smoltcp
- Commit completo testado: `8900453`
- Data da execução: 2026-12-15
- Ambiente: host Linux executando o guest `rdk-kernel` em QEMU RV64 `virt`
- Plataforma, versões, configuração e artefatos: QEMU 7.2.22, 256 MiB,
  um hart; hashes em `network-adaptive-poll/source-sha256.txt`
- Serviços reais utilizados e mocks existentes: guest QEMU com VirtIO Net,
  encaminhamento UDP/TCP local do QEMU e cliente de teste no host

## Prova de conceito funcional

Quando a IRQ da rede sinaliza trabalho ou a última passagem deixa quadros ou
respostas pendentes, o timer CLINT agenda a próxima passagem em 500
microssegundos. A janela rápida tem limite de 2.048 ticks consecutivos sem
uma IRQ VirtIO reconhecida. Uma nova IRQ reconhecida inicia outra janela.
Sem backlog, o quantum normal continua em 10 milissegundos.
Cada passagem permanece limitada a 128 quadros RX e uma chamada de egress
smoltcp.

| Critério de aceite | Resultado esperado | Resultado observado | Evidência preservada | Aprovado? |
|---|---|---|---|---|
| UDP concorrente sob spin stress | Receber 1.024 de 1.024 respostas | 1.024 recebidas, zero perda, RTT p95 de 268,66 ms | `network-adaptive-poll/spin-stress.uart` | Sim |
| Melhoria contra a fila desacoplada anterior | Reduzir o RTT p95 de 9.538,32 ms | 268,66 ms, redução de 97,2% | UART atual e `network-pending-queue/spin-stress-8x128.uart` | Sim |
| UDP e TCP normais | Sem perda e conteúdo TCP íntegro | 1.024 respostas, p95 de 258,66 ms; quatro sessões, 131.072 bytes verificados | `network-adaptive-poll/normal.uart`, `normal-kernel.sha256` | Sim |
| Fluxos de rede IPv4 e IPv6 | DHCP, UDP, TCP e NDP funcionais | Harness completo terminou com `RDK:NET:TEST:OK` | UART normal e de stress | Sim |
| Repouso do guest | Não manter o timer rápido sem trabalho | CPU QEMU de 0,8% em janela de 5 s | `network-adaptive-poll/idle-cpu.json`, `idle.uart` | Sim |
| Recuperação do kernel | OOM guest ainda recupera serviços | `RDK:M006:MEM:OOM:TEST:OK` | `network-adaptive-poll/oom-recovery.uart` | Sim |

Comandos de reprodução:

```text
RDK_NET_DIAGNOSTICS=1 RDK_SPIN_STRESS=1 ./build.sh
python3 scripts/test-network.py --udp-duration 3 --udp-clients 8 --udp-packets-per-client 128 --udp-concurrent-timeout 30 --tcp-sessions 4 --tcp-bytes 32768 --serial-log /tmp/m006-adaptive-500us-capped.uart
./build.sh
python3 scripts/test-network.py --udp-duration 3 --udp-clients 8 --udp-packets-per-client 128 --udp-concurrent-timeout 30 --tcp-sessions 4 --tcp-bytes 32768 --serial-log /tmp/m006-adaptive-normal.uart
python3 scripts/test-idle.py --output-dir /tmp/m006-idle-adaptive
RDK_OOM_RECOVERY_SELFTEST=1 ./build.sh
python3 scripts/test-memory-oom.py --output-dir /tmp/m006-adaptive-oom
./build.sh
```

Sob spin stress, o teste de carga UDP serializada processou 5.133 pacotes em
três segundos, com RTT p95 de 0,84 ms. A regressão normal processou 8.952
pacotes, com RTT p95 de 0,39 ms. A janela concorrente de oito emissores teve
268,66 ms sob spin stress e 258,66 ms no build normal. A medição de CPU host
para o teste estressado foi 126%, incluindo QEMU e o harness Python, portanto
não representa telemetria de CPU do guest.

## Falhas, segurança e recuperação

Uma tentativa de chamar `poll_egress` repetidamente no mesmo ciclo produziu
panic em `smoltcp` ao converter um handle em socket, antes de validar o
supervisor. O log `network-adaptive-poll/egress-repeat-failure.uart` preserva
a falha. Uma variante posterior que limitava o burst por progresso também
produziu o mesmo panic; a UART está em
`network-adaptive-poll/progress-counter-failure.uart` e essa variante foi
removida. A interação exata dessa segunda falha segue sob investigação. O
kernel mantém uma chamada de egress por passagem e melhora a cadência usando
o timer adaptativo.

O handler de panic passou a imprimir arquivo, linha e coluna na UART, o que
permitiu localizar a falha em `smoltcp` sem alterar o tratamento de erros do
guest. O limite de 128 quadros por passagem continua aplicado. A janela rápida
tem orçamento finito e retorna ao quantum normal se o backlog não progredir.

## Limitações e decisão

- O RTT p95 concorrente de 268,66 ms ainda é elevado para uma pilha madura.
- O resultado é de QEMU user networking, não de placa VirtIO física ou NIC.
- Nesta revisão inicial, IRQs reconhecidas podiam renovar a janela rápida.
  Essa política foi substituída pela janela com resfriamento descrita acima.
- Injeção real de tempestade, outros controladores FDT, SMP e hotplug seguem
  sem prova.
- O soak prolongado de rede e o wait/wake de rede por evento seguem pendentes
  no issue #13.
- CI: workflow `49784534668` passou no commit `4e7cd59`, com jobs RV64,
  AArch64, Rust e Aurora host. Artefatos de distribuição e UART foram
  preservados pelo workflow.
- Decisão: subentrega validada em QEMU, issue #13 e marco M006 permanecem
  abertos.
