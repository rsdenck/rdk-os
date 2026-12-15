# IRQ M-mode do VirtIO Block no QEMU virt

- Marco / tarefa: M006, roteamento PLIC e conclusão de armazenamento por IRQ
- Estado: Prova funcional integrada, restrita ao perfil QEMU virt RV64
- Data: 2026-12-14
- Ambiente: guest rdk-kernel em QEMU 7.2.22
- Kernel normal após restaurar o build: SHA-256 `46b71fcecacb709968dd312977e80873d5f390041f26d1aad3cab44b39d740a3`
- DTB e DTS do QEMU: [artefatos](m006-virtio-irq/)
- UARTs, comandos, versões e hashes de cada build: diretórios `block/`, `storage/`, `recovery/`, `network/` e `idle/`

## Perfil IRQ validado

O DTB local gerado pelo QEMU informa PLIC em `0x0c000000`, 96 fontes e
interrupção externa M-mode do hart 0. O primeiro VirtIO-MMIO está em
`0x10001000` com fonte 1. O driver associa os oito slots MMIO aos IDs 1 até 8.
O PLIC usa contexto M-mode do hart 0, prioridade, enable, threshold e os
registradores claim/complete.

Os drivers habilitam notificações nas filas VirtIO Block e Net e o roteador
habilita `mie.MEIE`. O trap externo faz claim, lê e reconhece o status MMIO,
registra a origem e faz complete no PLIC. Ele não inspeciona o ring DMA, não
processa armazenamento nem executa a pilha de rede. Ao sair do idle M-mode, o
loop consome eventos pendentes, chama os polls limitados fora do trap e agenda
clientes acordados. O timer continua executando os polls como fallback. O
caminho preserva o DMA estático e a validação existente de ID, comprimento e
status da conclusão.

O vetor de trap agora preserva `a0` e `t0` também quando a interrupção vem do
kernel. A restauração mantém `mscratch` em zero para frames M-mode. A prova de
armazenamento IRQ exige o marcador `RDK:M006:IRQ:VIRTIO_BLOCK:KERNEL:OK`, que
conta somente interrupções recebidas com MPP=M.

## Reprodução

```bash
RDK_BLOCK_IRQ_SELFTEST=1 ./build.sh
RDK_EXPECT_BLOCK_IRQ=1 KERNEL_BIN="$PWD/kernel.bin" python3 scripts/test-block-io.py --output-dir /tmp/block-irq-proof
RDK_STORAGE_IRQ_SELFTEST=1 ./build.sh
RDK_EXPECT_STORAGE_IRQ=1 KERNEL_BIN="$PWD/kernel.bin" python3 scripts/test-storage-ipc.py --output-dir /tmp/storage-irq-proof
RDK_NET_IRQ_SELFTEST=1 ./build.sh
RDK_EXPECT_NET_IRQ=1 KERNEL_BIN="$PWD/kernel.bin" python3 scripts/test-network.py --serial-log /tmp/network-irq.uart
RDK_STORAGE_RECOVERY_SELFTEST=1 ./build.sh
KERNEL_BIN="$PWD/kernel.bin" python3 scripts/test-storage-recovery.py --output-dir /tmp/storage-recovery-irq-proof
./build.sh
./test-boot.sh 10
python3 scripts/test-idle.py --output-dir /tmp/idle-irq-proof
cargo test --locked -p rdk-kernel
```

O build normal também mantém o roteamento PLIC e IRQ da fila Block ativos. Os
recursos `block-irq-selftest` e `storage-irq-selftest` só acrescentam
contadores e marcadores de aceite. A CI executa as duas provas com discos
temporários descartáveis.

| Critério | Resultado observado | Evidência | Aprovado |
|---|---|---|---|
| IRQ de fila Block, reconhecimento e retorno ao processo | Marcador IRQ exigido em escrita/leitura e reinício; cenários somente leitura e sem FLUSH cobrem suas semânticas funcionais sem exigir o marcador de IRQ | `block/*.uart` | Sim |
| IRQ recebida enquanto o kernel estava no idle M-mode | `RDK:M006:IRQ:VIRTIO_BLOCK:KERNEL:OK`, seguido de recuperação e resposta IPC | `storage/write-flush-read.uart` e `storage/restart.uart` | Sim |
| IRQ de VirtIO Net reconhecida | `RDK:M006:IRQ:VIRTIO_NET:OK`; DHCP, IPv4, IPv6, 7.921 respostas UDP, concorrência UDP sem perdas e quatro sessões TCP | `network/net-irq.uart` | Sim |
| Recuperação de armazenamento e regras de não repetição | Suíte de recuperação completa passou com roteamento PLIC ativo | `recovery/recovery-suite.uart` | Sim |
| Boot normal e isolamento | `test-boot.sh 10` passou | `boot-normal.uart` | Sim |
| Repouso | CPU guest medida em 0,8% | `idle/cpu.json` e `idle/idle.uart` | Sim |
| Regressão de rede | UDP 128/128 sem perda, quatro TCP com 131072 bytes, IPv4, IPv6 link-local e xHCI | `network/m006-irq-network.uart` e `results.txt` | Sim |
| Testes unitários do kernel | 13 testes passaram | `cargo-test.txt` e `results.txt` | Sim |

## Falhas, segurança e recuperação

O handler completa fontes desconhecidas sem acessar MMIO fora dos oito slots
VirtIO. Fonte 0 não gera complete. Um status MMIO vazio é tratado como evento
espúrio e não incrementa o contador de aceite. O serviço continua validando a
conclusão DMA fora do handler; timeout, reset confirmado, orçamento de
recuperação e política de não repetir escrita ou flush incertos continuam
ativos e passaram na suíte existente.

Durante a integração, `cargo test` inicialmente falhou porque a nova rotina
de idle referenciava a implementação de armazenamento excluída em builds de
teste. O loop idle foi restrito ao build bare metal. Depois da correção, os
13 testes unitários passaram.

## Limitações e decisão

- O mapa PLIC e a associação dos IDs vêm do perfil fixo QEMU virt. O kernel
  ainda não descobre PLIC e IRQs por FDT para placas físicas.
- A prova cobre VirtIO Block e Net em RV64 single-hart. xHCI, PCIe, SMP,
  interrupções em hardware físico, storm, hotplug e IRQ espúria injetada
  continuam pendentes.
- O poll por timer permanece como fallback. A prova não fecha a política de
  mascaramento, coalescência, quotas e diagnóstico de tempestades em geral.
- M006 e issues #13/#14 permanecem abertos. Esta entrega valida IRQs reais
  de Block e Net no perfil QEMU, além da conclusão adiada no idle M-mode, sem
  afirmar maturidade geral de IRQ.
