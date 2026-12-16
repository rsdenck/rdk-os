# Orçamento de polling de rede sob carga contínua

- Marco e tarefa: M006, reduzir latência sem permitir janela rápida ilimitada
- Estado: orçamento temporal implementado e testado em QEMU RV64
- Data: 2026-12-16
- Ambiente: QEMU virt, RV64, 256 MiB, um hart, build `spin-stress`
- Artefatos: [UARTs, versões e hash](m006-network-poll-budget/)

## Política

Quando a pilha reporta trabalho pendente, o timer executa até 2.048 polls
rápidos de 500 microssegundos. Em seguida, aplica 20 intervalos normais de
10 milissegundos, totalizando cerca de 200 ms de resfriamento. IRQs novas não
renovam o orçamento. Se um tick observar a fila sem trabalho pendente, o
estado reinicia e a próxima rajada começa com orçamento completo.

## Reprodução e resultado

```bash
cargo test --locked -p rdk-kernel
RDK_SPIN_STRESS=1 ./build.sh
RDK_SPIN_STRESS=1 KERNEL_BIN="$PWD/kernel.bin" python3 scripts/test-network.py \
  --udp-duration 3 --udp-clients 8 --udp-packets-per-client 128 \
  --udp-concurrent-timeout 30 --tcp-sessions 4 --tcp-bytes 32768 \
  --serial-log /tmp/m006-poll-budget-spin-1024.uart
./build.sh
./test-boot.sh 10
python3 scripts/test-idle.py --output-dir /tmp/m006-poll-budget-idle
```

- 18 testes unitários passaram. A unidade de política comprova limite, período
  normal após o limite e reinício somente após drenagem observada.
- A regressão transferiu 1.024 datagramas concorrentes, recebeu 1.024 e perdeu
  zero. RTT p95 foi 267,65 ms, contra 268,66 ms na medição de referência com a
  política que reiniciava o limite a cada IRQ.
- O mesmo boot processou 4.749 datagramas seriais em três segundos, RTT p95
  de 0,78 ms, e quatro sessões TCP com 131.072 bytes verificados.
- No build normal, 7.298 datagramas seriais passaram com RTT p95 de 0,54 ms;
  lote UDP concorrente recebeu 128 de 128, sem perdas, e quatro sessões TCP
  passaram. O guest em repouso mediu 1,0% de CPU em cinco segundos.
- O teste geral de rede também cobriu DHCPv4, IPv4, IPv6 link-local, xHCI e
  transporte TCP.
- Um primeiro ensaio sem resfriamento alternado mediu p95 de 1.164 ms no lote
  concorrente menor. A política com resfriamento foi mantida após retornar ao
  p95 de 267,65 ms no lote comparável de 1.024 datagramas.
- `git diff --check` passou.

Durante a validação, uma primeira chamada exigiu o marcador de autoteste de
IRQ sem compilar o feature `net-irq-selftest`, incompatível com a seleção
exclusiva de features de `build.sh`. O harness expirou esperando o marcador.
A carga foi repetida sem essa expectativa de marcador; o PLIC continuou
habilitado no build padrão de stress e a regressão passou. A validação de IRQ
com marcador exigido já está registrada em `m006-fdt-irq.md`.

## Falhas, segurança e limites

O orçamento evita que a chegada contínua de IRQs renove a janela rápida do
timer sem limite. Ele não comprova comportamento de tempestade PLIC: o teste
gera carga de rede de aplicação e não força uma linha IRQ espúria nem uma
fonte de dispositivo travada. Ainda faltam medição de CPU durante carga
contínua, injeção de tempestade, contenção entre vários fluxos, soak longo e
política explícita de mascaramento/coalescência.

Resultados e hash correspondem ao guest e ao build de stress registrados nos
artefatos. A evidência não conclui o issue #13 nem M006.
