# M006, antecipação de polling após IRQ VirtIO Net

- Marco / tarefa: M006, processamento de rede após interrupção
- Estado: prova parcial aprovada no guest QEMU RV64 e CI completa
- Escopo e dependências: PLIC, VirtIO Net, CLINT, polling da stack de rede, harness `scripts/test-network.py`
- Commit completo testado: `9b0ee16`; CI completa aprovada no run `50071402632`, [resultado](https://github.com/rsdenck/rdk-os/actions/runs/50071402632)
- Data da execução: 2026-12-17
- Ambiente: guest `rdk-kernel` em QEMU RV64 `virt`, um hart, host Linux no PVE
- Plataforma, versões, configuração e artefatos: QEMU 7.2.22; kernel SHA-256 `4237ad0c1e34303a8ddcdabe2e21ba59d948d2e57c6a5a8beb7fd186de966645`; UART LF SHA-256 `17797c49de8ec8b27bcc55ea1772daa6ece52929f95c613db41705fc9b8959df` em `m006-net-irq-event-poll/network.uart`
- Serviços reais utilizados e mocks existentes: VirtIO Net, stack de rede do guest e rede user-mode QEMU no host

## Prova de conceito funcional

Ao receber a primeira IRQ enquanto não há notificação pendente, o kernel marca
o evento e antecipa o compare do CLINT usando o orçamento de polling existente.
O compare é armado para até 500 microssegundos. IRQs adicionais enquanto a
pendência está marcada não rearmam o timer. O timer processa a stack fora do
handler externo. Se o guest estiver no caminho de idle, a rotina de idle também
pode consumir o evento e executar o poll adiado.

| Critério de aceite | Resultado esperado | Resultado observado | Evidência preservada | Aprovado? |
|---|---|---|---|---|
| IRQ PLIC real de VirtIO Net | Contador do source incrementado | `RDK:M006:IRQ:VIRTIO_NET:OK` | UART | Sim |
| Evento chega ao poll adiado | Poll associado à notificação executado fora do handler externo | `RDK:M006:NET:IRQ:DEFERRED_POLL:OK` | UART | Sim |
| Latência medida | Registrar ticks entre IRQ e poll | 37.797 ticks de 10 MHz, cerca de 3,78 ms | `RDK:M006:NET:IRQ:WAKE_TICKS=0x000093a5` na UART | Observado |
| Regressão de rede | UDP/TCP e IPv4/IPv6 íntegros | UDP 8.988/8.988; concorrência UDP 128/128 sem perdas; quatro sessões TCP passaram; `RDK:NET:TEST:OK` | UART e saída do harness | Sim |

Reprodução:

```text
RDK_NET_IRQ_SELFTEST=1 ./build.sh
RDK_EXPECT_NET_IRQ=1 KERNEL_BIN="$PWD/kernel.bin" python3 scripts/test-network.py --serial-log /tmp/m006-net-irq-event-poll.uart
```

## Falhas, segurança e recuperação

Uma primeira tentativa exigiu que toda IRQ acordasse o loop kernel idle. O
teste falhou porque a trap externa pode retornar ao processo U-mode interrompido,
e o poll ocorre depois pelo timer. A prova foi corrigida para validar o evento
adiado em ambos os caminhos. Uma primeira meta de 1 ms também falhou: as amostras
mediram 2,40 ms e 3,78 ms. O compare solicitado é 500 microssegundos, mas o tempo observado
inclui a latência de execução do guest no QEMU. O critério automatizado exige
que o poll adiado ocorra e registra a latência, sem impor um limite temporal
que dependa do escalonamento do host. A evidência não sustenta a meta de 500
microssegundos de latência observada. Se uma execução ultrapassar 10 ms, a UART
também informa `RDK:M006:NET:IRQ:LATENCY:OVER_10MS`.

O evento só é coalescido em um booleano, não enfileira cada IRQ. A primeira IRQ
pendente pode antecipar o timer uma vez. O polling continua fora do handler PLIC,
com o orçamento adaptativo já existente. Não há acesso de processo U-mode a
registradores do dispositivo.

## Limitações e decisão

- Isto reduz o atraso máximo esperado em relação a aguardar o compare normal, mas não implementa syscall de espera de rede nem bloqueio e wake de cliente U-mode.
- A evidência é de QEMU RV64 de um hart e não cobre tempestade/IRQ espúria, hotplug, outros controladores, hardware físico ou latência de rede em produção.
- Issue #13 e M006 permanecem abertos. A meta de 500 microssegundos precisa de repetição e distribuição de latência, e a API de espera/wake de rede continua pendente.
- Decisão: integração parcial funcional, sem fechar o issue ou o marco.
