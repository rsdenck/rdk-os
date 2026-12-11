# M006: descoberta VirtIO Block

Estado: descoberta validada; driver de I/O em desenvolvimento.
Data: 2026-12-11. Código testado: 36ea89ff8cf0d176cba321f6f2ffd2f7f2640134b48b3bc34e1dd9c3a293ca64.
Guest: rdk-kernel RV64, QEMU 7.2.22 Debian, virt, 256 MiB, bios none,
VirtIO MMIO moderno. SHA-256 kernel.bin:
`5ab093374ba7ad302063dbcb11b6ba48966a9f989da00231cec9ce3e87372419`.

Reprodução: `./build.sh && python3 scripts/test-block-discovery.py --output-dir /tmp/rdk-block-proof`.
O script cria disco raw temporário de 4 MiB e o remove ao terminar.
Não utiliza discos do usuário. Cada boot tem janela de observação de 20 s.

| Critério | Esperado | Observado |
|---|---|---|
| Sem dispositivo | BOOT:OK e BLOCK:ABSENT | Aprovado |
| Disco de 4 MiB | BOOT:OK, DISCOVERED e capacidade 0x2000 setores | Aprovado |

Saída preservada da execução final:

```text
RDK:BLOCK:TEST:OK disk_present=False
RDK:BLOCK:TEST:OK disk_present=True
```

A descoberta não escreve dados nem negocia filas. A leitura da capacidade
usa ConfigGeneration com oito tentativas no máximo. Dispositivo legado e
configuração instável têm caminhos de rejeição, ainda sem injeção de falha
validada. Não há interface userspace nesta entrega; autorização de I/O,
DMA, leitura/escrita/flush, recuperação e persistência continuam pendentes.
Não conclui o issue #14 nem M006. CI desta revisão ainda não confirmada.

## Ampliação da regressão

A prova passa a respeitar KERNEL_BIN (artefato distribuído na CI), guardar
UART por cenário, comandos, versão QEMU e SHA-256 do kernel. Também verifica
rejeição do transporte legado. A CI executa essa prova e publica block-proof
mesmo quando uma etapa falha. Esta cobertura continua restrita à descoberta.

Execução local da ampliação: os cenários absent, modern e legacy passaram,
com boot preservado nos três. Logs em /tmp/rdk-block-ci-proof nesta sessão;
as execuções futuras da CI preservam o conjunto como artifact block-proof.
