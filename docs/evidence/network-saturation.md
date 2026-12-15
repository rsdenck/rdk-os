# Carga concorrente de rede e capacidade VirtIO

## Alteração

O RX VirtIO usa até 128 descritores, em vez de 32. O poll de rede pode consumir
até 128 quadros por tick. A fila UDP de aplicação e o limite de processamento
por poll passaram de 64 e 32 para 128 pacotes. O driver TX agora mantém vários
slots independentes ocupados até que o dispositivo conclua cada descritor.
O harness permite configurar a janela de coleta de respostas UDP e preserva
a UART também quando o teste falha.

## Validação

Ambiente: QEMU 7.2.22, RV64 `virt`, um hart, 256 MiB, VirtIO Net. Comandos
principais:

```text
RDK_SPIN_STRESS=1 ./build.sh
python3 scripts/test-network.py --udp-duration 3 --udp-clients 8 --udp-packets-per-client 128 --udp-concurrent-timeout 30 --tcp-sessions 4 --tcp-bytes 32768 --serial-log /tmp/m006-network-rx128-stress-failure.uart
./build.sh
python3 scripts/test-network.py --udp-duration 3 --udp-clients 8 --udp-packets-per-client 128 --udp-concurrent-timeout 30 --tcp-sessions 4 --tcp-bytes 32768 --serial-log /tmp/m006-network-rx128-normal-burst.uart
```

O build normal recebeu 1.024 de 1.024 datagramas concorrentes, sem perda,
com RTT p95 de 258,01 ms. Quatro sessões TCP transferiram 131.072 bytes,
validadas byte a byte. A regressão completa de IPv4, IPv6 link-local, DHCP e
VirtIO também passou. Um caso menor com quatro emissores passou 128 de 128 e
teve RTT p95 de 66,37 ms.

Sob spin stress, o caso de oito emissores recebeu 281 de 1.024 respostas após
uma janela de 30 segundos, com RTT p95 de 2.565,04 ms. Uma execução anterior
do mesmo caso recebeu 282. O teste menor serializado processou 298 pacotes em
3 segundos. Aumentar os buffers melhorou o resultado de uma baseline de 158
respostas com filas antigas, mas não eliminou as perdas sob saturação. A falha
fica registrada, não é classificada como validação aprovada.

O artefato `kernel.bin` cresceu de aproximadamente 601 KiB para 791 KiB no
build release devido aos buffers fixos maiores. Os hashes das fontes, a versão
do QEMU e as UARTs das execuções normal e estressada estão neste diretório.

## Diagnóstico e limitações

O resultado separa o comportamento do build normal do perfil com uma tarefa
U-mode sem yield. O build normal sustenta o burst medido. Sob spin stress,
mesmo com 30 segundos para coletar respostas, 742 datagramas não retornaram.
O gargalo está no caminho de serviço de rede sob contenção de CPU. Ainda falta
instrumentar quadros recebidos pelo VirtIO, datagramas aceitos pela fila UDP,
respostas submetidas ao TX e conclusões TX. Portanto, não atribuir toda a perda
a um único estágio do driver.

A fila continua limitada e o perfil usa um hart em QEMU. Não é uma medição de
NIC física, vazão máxima, SMP ou tempestade de IRQ. Issue #13 permanece aberto.
Após o teste, `./build.sh` restaurou o kernel normal.
