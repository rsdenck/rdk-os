# M006, cem ciclos de recuperação após OOM

- Marco / tarefa: M006, repetição da recuperação de dois serviços sob OOM e fragmentação
- Estado: Validado localmente em QEMU
- Escopo e dependências: alocador físico, supervisor e harness de boot
- Commits completos testados: `ff63e50` amplia a prova e `663ea3b` ajusta o timeout do harness
- Data da execução: 2026-12-16
- Ambiente: guest `rdk-kernel` em QEMU RV64 `virt`
- Plataforma, versões, configuração e artefatos: QEMU 7.2.22, 256 MiB, um hart, sem NIC; SHA-256 do kernel autoteste `58fc24a0ef6d460d223f3c0bf3dda9e6b8a809ad11ccff1ac2457bc539408cda`; SHA-256 da UART `fdc9ef04ef13bac22691562b3881037a7b1802bda70a34ddd75fc00f22041811`
- Serviços reais utilizados e mocks existentes: duas entradas de serviço controladas pelo autoteste do kernel, sem serviços de produto ou dispositivos

## Prova de conceito funcional

O autoteste executa cem rodadas da sequência de falha de dois serviços,
exaustão de slots e memória, adiamento de reinícios, fragmentação que impede
um bloco alinhado de 64 KiB, recuperação independente e devolução de páginas.
O harness verifica os marcadores ordenados de cada rodada e o marcador final.

| Critério de aceite | Resultado esperado | Resultado observado | Evidência preservada | Aprovado? |
|---|---|---|---|---|
| Cem sequências OOM no mesmo guest | Rodadas 1 a 100 completam em ordem | `RDK:M006:MEM:OOM:SOAK:ROUND=0x00000001:OK` até `0x00000064:OK` e `SOAK:100:OK` | `soak100/oom.uart` | Sim |
| Recuperação sob fragmentação | Ambos serviços recuperam e as páginas retornam em cada rodada | Harness validou marcadores de recuperação e reclaim em sequência | `soak100/oom.uart` | Sim |
| Regressão do build normal | Boot normal termina com marcadores de sucesso | `./build.sh` e `./test-boot.sh 10` passaram, incluindo `RDK:BOOT:OK` e `RDK:M006:IDLE:OK` | `boot.log` local e saída do harness | Sim |
| Reprodução | Build de autoteste e execução terminam sem falha | `RDK:M006:MEM:OOM:TEST:OK` | `soak100/command.txt`, `qemu-version.txt`, `kernel.sha256` | Sim |

Comandos:

```text
RDK_OOM_RECOVERY_SELFTEST=1 ./build.sh
python3 scripts/test-memory-oom.py --output-dir /tmp/m006-oom-soak-100-timeout
./build.sh
./test-boot.sh 10
```

## Falhas, segurança e recuperação

O autoteste usa estruturas internas do kernel e não grava em dispositivos. O
guest desabilita interrupções e para em estado controlado após a última rodada.
O harness falha com panic, trap inesperado, marcador explícito de erro,
marcador ausente ou ordem incorreta. Uma execução inicial encontrou um trap de
stack depois dos marcadores porque o guest continuava o boot normal; o perfil
de autoteste agora para após a prova e o harness aguarda uma janela de
estabilidade antes de aceitar. A primeira CI expirou no limite anterior de 20
segundos antes de observar todos os marcadores. O timeout padrão foi elevado a
90 segundos, pois a sequência tem cem recuperações completas. O build normal
foi restaurado e o boot de regressão passou.

## Limitações e decisão

- Cem ciclos repetidos ampliam a detecção de regressões de recuperação, mas
  não medem duração contínua nem concorrência de serviços de produto.
- Não foram medidos CPU, heap retido ao longo do tempo ou memória em workload
  contínuo. O issue #10 e o critério de soak prolongado do M006 continuam
  abertos.
- Hardware físico, SMP e homologação no PVE não foram cobertos.
- CI inicial `49875418894` falhou somente pelo timeout anterior de 20 segundos.
  A repetição passou em [49876602053](https://github.com/rsdenck/rdk-os/actions/runs/49876602053), incluindo o timeout de 90 segundos.
- Decisão: subentrega validada em QEMU, M006 permanece aberto.
