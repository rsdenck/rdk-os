# Fragmentação física e recovery de serviço

## Prova

O autoteste OOM esgota os blocos contíguos de 64 KiB no alocador físico do
guest. Para criar fragmentação determinística, ele devolve o último bloco,
libera 15 páginas e retém uma página de 4 KiB. O supervisor tenta reiniciar o
serviço enquanto ainda existem páginas livres, mas nenhum bloco contíguo
alinhado. O restart continua adiado. Ao liberar a página restante, o bloco é
reunido, o serviço reinicia e a contagem de páginas volta ao valor inicial.

## Validação

- Ambiente: QEMU RV64 `virt`, 256 MiB, um hart, QEMU 7.2.22.
- Comandos: `RDK_OOM_RECOVERY_SELFTEST=1 ./build.sh` e `python3 scripts/test-memory-oom.py --output-dir /tmp/oom-fragmentation-review`.
- Resultado: `RDK:M006:MEM:OOM:TEST:OK` e `RDK:BOOT:OK`.
- UART confirma em ordem: `OOM:EXHAUSTED`, `OOM:RESTART_DEFERRED`, `OOM:FRAGMENTED`, `OOM:RESTART_RECOVERED` e `OOM:RECLAIMED`.
- A asserção observou exatamente mais 15 páginas livres que no OOM e confirmou `process_slot()` sem bloco contíguo disponível.
- SHA-256 do kernel de teste: `f2dd2e640cac049712a100305f2f40c055bd2ec32b9d2f2075dbb2bd6e754ea9`.
- Fontes durante a prova: `kernel/src/main.rs` `afdcba6b2004b3612db09ae4c1baf9c221b12e8c9b5f25cb7e3ab7de9ae56945`, `kernel/src/mem.rs` `747bf49c9dda14e00425dd46daf8bf11074a807b2fb7cfe44ed9ccc7ad6b324d`, `scripts/test-memory-oom.py` `a1c6e0b9046b001b41699b3139b2d117460dd2dc0dd8ca6b6ceb5d3ee91497b2`.
- Artefatos: [UART](m006-memory-fragmentation/oom.uart), [comando](m006-memory-fragmentation/command.txt), [hash](m006-memory-fragmentation/kernel.sha256), [QEMU](m006-memory-fragmentation/qemu-version.txt).
- Após o autoteste, `./build.sh` restaurou o kernel normal e `./test-boot.sh 10` passou com `RDK:BOOT:OK` e `RDK:M006:IDLE:OK`.

## Limitações

A prova original cobria um serviço. A nova prova multi serviço cobre dois
restarts simultâneos durante OOM e fragmentação, com recuperação observada
separadamente para cada serviço. Não mede soak prolongado, custo de CPU sob
pressão, nem valida hardware físico ou SMP. O issue #10 permanece aberto.

## Dois serviços sob OOM e fragmentação

Ambiente: QEMU RV64 `virt`, 256 MiB, um hart, QEMU 7.2.22. O teste cria e
registra dois serviços, confirma a falha de ambos, esgota os blocos de 64 KiB,
e adia os dois restarts. Depois mantém somente uma página livre em um bloco,
confirma que ambos continuam sem poder reiniciar, recompõe a primeira região
contígua e recupera os serviços um a um. Por fim, libera todas as alocações e
exige a contagem física anterior ao teste.

Comandos usados:

```text
RDK_OOM_RECOVERY_SELFTEST=1 ./build.sh
python3 scripts/test-memory-oom.py --output-dir /tmp/m006-multi-oom
```

Resultado: quatro boots independentes passaram, incluindo três repetições.
Cada UART contém `SERVICES2:FAULTED`, `RESTARTS2:DEFERRED`,
`FRAGMENTED`, `SERVICE1:RECOVERED`, `SERVICE2:RECOVERED` e `RECLAIMED`, nessa
ordem. O script valida a ordem dos marcadores e falha em panic ou marcador de
autoteste falho.

O hash do kernel foi `dbaf99cec8657d7415e168bda80a9fa68ab34093397370229a9fdb8cde369136`.
Artefatos de comando, versão do QEMU, hash e quatro logs seriais estão em
[`multi-service/`](m006-memory-fragmentation/multi-service/).

Limitação restante: esta é uma prova de OOM e fragmentação com duas entradas
de serviço, não um soak prolongado. Ela não mede a CPU enquanto serviços reais
executam trabalho concorrente. Essa validação continua aberta no issue #10.
