# M006, repetição de recuperação após OOM

- Marco / tarefa: M006, recuperação de dois serviços sob OOM e fragmentação
- Estado: Validado localmente e no CI
- Escopo e dependências: alocador físico e supervisor de serviços no guest
- Commit completo testado: `9198ccf`
- Data da execução: 2026-12-15
- Ambiente: guest `rdk-kernel` em QEMU RV64 `virt`
- Plataforma, versões, configuração e artefatos: QEMU 7.2.22, 256 MiB,
  um hart, sem dispositivo de rede, hash do kernel em `kernel.sha256`
- Serviços reais utilizados e mocks existentes: entradas de serviço e tarefas
  controladas pelo autoteste do kernel; sem serviços de produto ou hardware

## Prova de conceito funcional

O autoteste repete dez vezes no mesmo boot a sequência de falha de dois
serviços, exaustão de slots e memória, adiamento de reinícios, fragmentação
que impede a reserva de um bloco alinhado de 64 KiB, recuperação individual
dos serviços e liberação de todas as páginas. Cada rodada verifica a contagem
de páginas livres ao final. O harness exige os dez marcadores de rodada em
ordem, além dos marcadores de falha, adiamento, fragmentação, recuperação e
reivindicação de memória.

| Critério de aceite | Resultado esperado | Resultado observado | Evidência preservada | Aprovado? |
|---|---|---|---|---|
| Dez sequências OOM completas no mesmo guest | Dez rodadas recuperam ambos os serviços | `RDK:M006:MEM:OOM:SOAK:ROUND=0x00000001:OK` até `0x0000000a:OK` | `oom.uart` | Sim |
| Adiamento sob exaustão e fragmentação | Ambos os reinícios aguardam bloco contíguo | `RESTARTS2:DEFERRED` e `FRAGMENTED` em cada rodada | `oom.uart` | Sim |
| Recuperação e devolução de memória | Serviços recuperados individualmente e páginas restauradas | `SERVICE1:RECOVERED`, `SERVICE2:RECOVERED`, `RECLAIMED` em cada rodada | `oom.uart` | Sim |
| Reprodução | Build do autoteste e execução do harness terminam sem falha | `RDK:M006:MEM:OOM:TEST:OK` | `command.txt`, `qemu-version.txt`, `kernel.sha256` | Sim |

Comandos executados:

```text
RDK_OOM_RECOVERY_SELFTEST=1 ./build.sh
python3 scripts/test-memory-oom.py --output-dir /tmp/m006-oom-soak-final
```

## Falhas, segurança e recuperação

O autoteste preserva limites estáticos do kernel e não acessa dispositivos de
armazenamento. A recuperação é validada após OOM e fragmentação, inclusive a
negação temporária de reinício até existir um bloco contíguo adequado. O
harness falha se faltar qualquer rodada, se a ordem dos marcadores divergir,
ou se o guest emitir marcador de falha ou panic.

Uma primeira execução do harness expirou porque o validador esperava o número
da rodada sem o prefixo hexadecimal `0x` que o kernel imprime. O formato
esperado foi corrigido e a execução repetida passou. A falha era no teste,
sem alteração do comportamento do kernel.

## Limitações e decisão

- Dez ciclos repetidos no mesmo boot não equivalem a soak prolongado.
- O teste usa falhas e tarefas controladas, sem carga concorrente contínua de
  serviços reais e sem medição de CPU ou retenção de heap ao longo do tempo.
- Hardware físico, SMP e homologação no PVE não foram cobertos.
- O issue #10 permanece em andamento até executar o soak prolongado pedido.
- CI: workflow `49679133764` passou no commit `c9b64d7`, cobrindo os commits
  de código e os artefatos desta prova.
- Decisão: subentrega validada em QEMU, marco M006 permanece aberto.
