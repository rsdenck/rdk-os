# M006, soak de armazenamento IPC com 1.024 leituras

- Marco / tarefa: M006, concorrência e carga prolongada do serviço de armazenamento
- Estado: prova local e CI completa aprovadas em dois boots guest QEMU RV64
- Escopo e dependências: sessões IPC de armazenamento, contrapressão, VirtIO Block, DMA, flush e leitura após reinício
- Commit completo testado: `12f196f`; CI aprovada no run `50087593153`, [resultado](https://github.com/rsdenck/rdk-os/actions/runs/50087593153)
- Data da execução: 2026-12-17
- Ambiente: guest `rdk-kernel` em QEMU RV64 `virt`, 256 MiB, um hart, host Linux no PVE
- Plataforma, versões, configuração e artefatos: QEMU 7.2.22; kernel SHA-256 `eac2e66473e042d57ef3f86fed07eb03b66a6f81b063e16345be78dffc8ee72e`; UARTs normalizadas para LF com SHA-256 `e37175707eca6ad31d0f074df48812f60ef044f7a5a110332d5cad873d608dcc`; comandos e versões em `m006-storage-ipc-soak/`
- Serviços reais utilizados e mocks existentes: cliente U-mode, serviço IPC e driver VirtIO Block; disco raw descartável temporário

## Prova de conceito funcional

O perfil `RDK_STORAGE_SOAK_SELFTEST=1` configura o peer U-mode para completar
1.024 leituras IPC em cada boot. Para cada leitura ele também tenta uma segunda
submissão e exige `QueueFull` antes de acesso ao disco, então recebe a resposta
da operação ativa. O harness usa a mesma imagem raw descartável de 4 MiB em dois
guests sequenciais. O primeiro guest verifica conteúdo no host depois de
write/flush/read; o segundo inicia sobre a imagem persistida e repete a leitura.

| Critério de aceite | Resultado esperado | Resultado observado | Evidência preservada | Aprovado? |
|---|---|---|---|---|
| Carga concorrente por guest | 1.024 leituras concluídas e contrapressão em cada uma | `RDK:STORAGE:PEER:SOAK:1024:OK` e `RDK:STORAGE:PEER:CONCURRENT:OK` em ambos os boots | UARTs `write-flush-read` e `restart` | Sim |
| Integridade de write/flush/read | Conteúdo de 512 bytes igual ao padrão determinístico | Harness verificou conteúdo no disco descartável após o primeiro guest | `write-flush-read.uart`, comando preservado | Sim |
| Persistência entre boots | Segundo guest lê dados confirmados pelo flush | Segundo guest emitiu `RDK:STORAGE:USER:RW:FLUSH:OK` | `restart.uart` | Sim |
| Recuperação e encerramento | Serviço recuperado; páginas liberadas | `RDK:STORAGE:RECOVERED` e `RDK:M006:MEM:LIVE_PAGES=0x00000000` em ambos os boots | UARTs | Sim |

Reprodução:

```text
RDK_STORAGE_SOAK_SELFTEST=1 ./build.sh
RDK_EXPECT_STORAGE_SOAK=1 KERNEL_BIN="$PWD/kernel.bin" python3 scripts/test-storage-ipc.py --output-dir /tmp/m006-storage-ipc-soak
./build.sh
```

O harness terminou os dois boots em aproximadamente 25 segundos. Cada guest
completa 1.024 leituras aceitas e 1.024 submissões rejeitadas por contrapressão.

## Falhas, segurança e recuperação

O teste falha por timeout de 20 segundos em cada guest, falha do peer, ausência
de qualquer marcador exigido ou divergência nos bytes lidos pelo host. A imagem
é criada em diretório temporário, usada apenas por QEMU e removida no fim. A
prova não toca em discos do host fora desse arquivo. O guest seguinte valida
persistência lógica após a sequência de flush.

## Limitações e decisão

- São dois boots e 2.048 leituras IPC no total, não um soak de horas nem carga em hardware físico.
- O teste não prova recuperação de perda de energia, falha física de flush, IRQ storm, hotplug, SMP ou controlador diferente de VirtIO Block.
- Issue #14 e M006 permanecem abertos. Faltam carga muito prolongada, sessões dinâmicas, concorrência SMP e homologação PVE dedicada.
- Decisão: carga concorrente de 1.024 leituras e persistência entre dois guests validadas nesta configuração.
