# M006, soak IPC de armazenamento com 10.000 leituras

- Marco / tarefa: M006, carga ampliada e persistência do serviço IPC de armazenamento
- Estado: prova local aprovada em dois boots QEMU RV64
- Escopo e dependências: cliente U-mode, IPC, contrapressão, VirtIO Block, DMA, flush e persistência
- Commit completo testado: `96d5f9d`; CI completa aprovada no [run `50121649434`](https://github.com/rsdenck/rdk-os/actions/runs/50121649434), com perfil de 1.024 leituras
- Data da execução: 2026-12-17
- Ambiente: guest `rdk-kernel` em QEMU RV64 `virt`, 256 MiB, um hart, host Linux no PVE
- Plataforma, versões, configuração e artefatos: QEMU 7.2.22; 10.000 leituras por guest; kernel SHA-256 `e2c506736945a59fe5e115ae03508bb220d5f351c3a18063a2df42cbfc61ebe9`; UARTs normalizadas para LF com SHA-256 `8ee87c1a03365ec6bea5e4a98b8e847b21dcf59c3469b2eea30e6c55d354f9ef`; duração e CPU do processo QEMU em arquivos `*.cpu.txt`; contagem, versões e comandos em `m006-storage-ipc-soak-10000/`
- Serviços reais utilizados e mocks existentes: serviço IPC e driver VirtIO Block do guest; imagem raw descartável de 4 MiB

## Prova de conceito funcional

O perfil configurável executou 10.000 leituras por guest em dois boots
sequenciais usando a mesma imagem descartável. Para cada operação aceita, o
peer também tentou enviar uma segunda requisição e exigiu `QueueFull` antes de
qualquer novo acesso ao disco. O primeiro guest validou write/flush/read e o
conteúdo da imagem no host. O segundo guest confirmou os dados persistidos
antes de iniciar uma nova escrita. Ambos encerraram o peer, recuperaram o
serviço e liberaram as páginas do guest.

| Critério de aceite | Resultado esperado | Resultado observado | Evidência preservada | Aprovado? |
|---|---|---|---|---|
| Carga IPC por guest | 10.000 leituras aceitas com contrapressão | Marcador `RDK:STORAGE:PEER:SOAK:10000:OK` nos dois boots | Duas UARTs e `storage-soak-rounds.txt` | Sim |
| Persistência entre guests | Segundo boot lê os dados confirmados antes de reescrever | `RDK:STORAGE:USER:RW:FLUSH:OK` nos dois boots; host verificou o setor após o primeiro | `write-flush-read.uart`, `restart.uart`, comandos | Sim |
| Integridade da contrapressão | Requisição duplicada retorna `QueueFull` | Peer completou todas as iterações sem marcador de falha | `RDK:STORAGE:PEER:CONCURRENT:OK` nos dois boots | Sim |
| Recurso após carga | Sem páginas vivas após término do workload | `RDK:M006:MEM:LIVE_PAGES=0x00000000` nos dois boots | UARTs | Sim |
| CPU observada no host | Registrar duração e CPU do QEMU por boot | 2,82% em 109,90 s e 2,82% em 108,80 s | Arquivos `.cpu.txt` e `results.txt` | Observado, métrica host |

Reprodução:

```text
RDK_STORAGE_SOAK_ROUNDS=10000 RDK_STORAGE_SOAK_SELFTEST=1 ./build.sh
RDK_EXPECT_STORAGE_SOAK=1 RDK_STORAGE_SOAK_ROUNDS=10000 KERNEL_BIN="$PWD/kernel.bin" python3 scripts/test-storage-ipc.py --output-dir /tmp/m006-storage-soak-10000 --timeout-seconds 300
./build.sh
```

## Falhas, segurança e recuperação

O build aceita somente 1.024 ou 10.000 iterações para esse perfil. O harness
limita cada guest a 300 segundos, termina o QEMU e falha diante de timeout,
marcador de falha, ausência da contagem configurada ou divergência dos bytes
do disco. A imagem de 4 MiB é temporária e removida pelo harness. Não há acesso
a discos persistentes do host.

A CPU registrada caracteriza o processo QEMU no host. Ela não mede a CPU guest.
O cálculo usa ticks de usuário e sistema em `/proc/<pid>/stat` e o tempo
decorrido em cada guest.

## Limitações e decisão

- O workload cobre 20.000 leituras em dois guests. Soak contínuo de horas segue sem teste.
- A persistência é lógica em QEMU com cache writeback e flush VirtIO. Não prova perda real de energia, defeito físico, outras controladoras, SMP ou hardware PVE.
- A CI exercita o perfil de 1.024 leituras. O perfil ampliado de 10.000 leituras por guest foi executado localmente no PVE host, não em VM dedicada.
- Issue #14 e M006 permanecem abertos. Ainda faltam soak de horas, falhas físicas de flush, sessões dinâmicas e homologação PVE dedicada.
- Decisão: carga ampliada, contrapressão, recuperação e persistência entre dois boots validadas no perfil QEMU RV64.
