# M006, OOM, UDP concorrente e conclusão DMA

Data: 14/12/2026. Guest QEMU virt RV64, um hart e 256 MiB. As variantes de
teste são compiladas separadamente e não fazem parte do kernel distribuído.

## Recuperação após OOM real

Comando:

```bash
RDK_OOM_RECOVERY_SELFTEST=1 ./build.sh
python3 scripts/test-memory-oom.py --output-dir /tmp/oom-proof
./build.sh
```

A prova esgota o alocador físico do guest, solicita reinício de um serviço
supervisionado, observa o adiamento por falta de memória, devolve uma região,
repete a tentativa e confirma a recuperação e a limpeza de todas as páginas.
Os quatro marcadores UART estão em [oom.uart](m006-combined/oom.uart).
O hash do kernel, versão QEMU e comando estão preservados na mesma pasta.
O build normal foi restaurado e `test-boot.sh 10` passou.

Limite: o cenário é um autoteste M-mode antes do ciclo operacional normal.
Ele usa o alocador físico real e a máquina de estados real do supervisor,
mas não estressa múltiplos serviços concorrentes durante OOM.

## UDP concorrente

Kernel testado com SHA-256 `6aec905288e62b16ccb8871b86bde45d1b62a1de12ba73007e754ebb13914770`.
O teste aumentou os buffers UDP com limites fixos, drenagem por lotes e
negociação do anel VirtIO entre 8 e 32 descritores, conforme o dispositivo.

| Carga | Recebidos | Perdidos | Outros resultados |
|---|---:|---:|---|
| 2 emissores, 4 pacotes cada | 8 de 8 | 0 | Quatro TCP simultâneos passaram |
| 4 emissores, 32 pacotes cada | 69 de 128 | 59 | Quatro TCP simultâneos passaram |

DHCPv4, UDP serializado, IPv6 link-local, UDP IPv6 e xHCI passaram nas duas
execuções. As [UARTs 2x4](m006-combined/udp-2x4.uart) e
[4x32](m006-combined/udp-4x32.uart) preservam o guest. A melhoria de fila
resolve o caso curto, mas não elimina perda na carga maior. A causa ainda
pode envolver o polling ou a rede virtual do QEMU.

## Conclusão DMA inválida

A suíte `RDK_STORAGE_RECOVERY_SELFTEST` injeta um comprimento `used.len`
incorreto na conclusão VirtIO. O guest recusa a leitura e conserva o buffer
DMA até confirmar reset. Em seguida, a leitura válida passa sem repetir a
submissão anterior. Ver [UART](m006-combined/storage-invalid-length.uart).

## Validações integradas

`cargo test --locked -p rdk-kernel` passou com 13 testes. `./build.sh`,
`bash -n build.sh`, `python3 -m py_compile` dos scripts de teste e
`git diff --check` passaram. As provas anteriores de repouso, memória,
permissões ELF, armazenamento e carga UDP por 30 segundos continuam em
[cpu-memory](cpu-memory.md), [ELF](elf-permissions.md) e
[network soak](network-soak-30s.md).

M006 segue em andamento. IRQ VirtIO, perda UDP em rajadas maiores, SMP,
proteção W^X da imagem do kernel em operação e homologação no PVE permanecem
pendentes.
