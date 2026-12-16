# Descoberta FDT de PLIC e IRQs VirtIO

- Marco e tarefa: M006, descoberta de IRQ de dispositivo
- Estado: prova funcional integrada no guest QEMU RV64, perfil single-hart
- Data: 2026-12-16
- Ambiente: QEMU virt, 256 MiB, `-bios none`, boot raw do `rdk-kernel`
- Perfil observado: PLIC `0x0c000000`, 96 fontes, oito nós `virtio,mmio`
- Evidência detalhada: [UARTs e metadados](m006-fdt-irq/)

## Implementação

O entrypoint preserva `a1` e o entrega a `rust_main` como endereço FDT. Antes
de inicializar a memória, o kernel valida magic, tamanho, offsets dos blocos,
alinhamento e limites do cabeçalho. O parser usa arrays fixos, limita o FDT a
1 MiB e a profundidade a 24 nós. Não aloca memória dinâmica.

A descoberta aceita PLIC compatível com `riscv,plic0` ou
`sifive,plic-1.0.0`, com phandle, região MMIO suficiente para o contexto
M-mode zero, `#interrupt-cells` igual a 1 e primeira entrada
`interrupts-extended` no código 11 de interrupção externa M-mode. Fontes são
limitadas pelo `riscv,ndev`. O vínculo VirtIO usa `reg`, `interrupt-parent` e
`interrupts`; duplicatas, fontes inválidas, árvores truncadas ou geometrias
incompatíveis não são aceitas. A configuração dinâmica do PLIC mantém a
associação entre endereço MMIO e fonte para reconhecimento no handler.

## Reprodução e resultados

```bash
cargo test --locked -p rdk-kernel
./build.sh
./test-boot.sh 10
RDK_NET_IRQ_SELFTEST=1 ./build.sh
RDK_EXPECT_NET_IRQ=1 KERNEL_BIN="$PWD/kernel.bin" python3 scripts/test-network.py --serial-log /tmp/net-irq.uart
RDK_STORAGE_IRQ_SELFTEST=1 ./build.sh
RDK_EXPECT_STORAGE_IRQ=1 KERNEL_BIN="$PWD/kernel.bin" python3 scripts/test-storage-ipc.py --output-dir /tmp/storage-irq
./build.sh
```

Resultados observados nesta revisão:

- 17 testes unitários passaram, incluindo árvore FDT sintética válida, magic
  inválido, cabeçalho truncado e tamanho inconsistente.
- Boot normal passou e imprimiu `RDK:M006:FDT:IRQ_PROFILE:OK`,
  `RDK:M006:FDT:VIRTIO_COUNT=0x00000008` e `RDK:BOOT:OK`.
- VirtIO Net passou com IRQ observada, 8.899 datagramas UDP sequenciais,
  128 de 128 respostas concorrentes, quatro sessões TCP, IPv4 e IPv6
  link-local.
- VirtIO Block passou leitura, escrita, flush, reinício e observou
  `RDK:M006:IRQ:VIRTIO_BLOCK:KERNEL:OK` no perfil com IRQ.
- `git diff --check` passou.

As versões QEMU, hashes do kernel normal, UARTs e comandos de armazenamento
estão preservados nesta pasta. O teste de rede exige sockets locais e foi
executado fora do sandbox.

## Segurança, falhas e recuperação

Se o DTB estiver ausente ou inválido, o kernel registra
`RDK:M006:FDT:IRQ_PROFILE:UNAVAILABLE` e não habilita o PLIC. O polling por
timer permanece como caminho de recuperação. A estrutura é limitada para
evitar leituras fora do tamanho anunciado e uso de memória sem limite. O
endereço inicial do DTB vem do protocolo de boot da plataforma, portanto a
rotina assume que o firmware entregou um endereço legível em RAM.

Não foi injetado FDT malicioso no guest nem fonte IRQ espúria no PLIC. O
contexto descoberto ainda é específico ao hart 0 em M-mode. A associação de
dispositivos encontrada não adiciona suporte de driver a dispositivos que o
kernel não implementa.

## Limitações

Esta prova substitui o mapa fixo de PLIC e slots VirtIO pelo DTB no perfil
QEMU virt. Ela não conclui descoberta genérica para controladores distintos,
SMP, hotplug, tempestade de IRQ, hardware físico ou homologação PVE. O timer
continua como fallback, e os issues #13 e #14 permanecem abertos.
