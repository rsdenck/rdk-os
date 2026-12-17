# IRQ M-mode do VirtIO Block no QEMU virt

- Marco / tarefa: M006, roteamento PLIC e conclusão de armazenamento por IRQ
- Estado: Prova funcional integrada, restrita ao perfil QEMU virt RV64
- Data: 2026-12-15
- Ambiente: guest rdk-kernel em QEMU 7.2.22
- Kernel normal após restaurar o build: SHA-256 `3e0cb6d4d2bd41aa1c3bb58355fcdbd67c64cd6745a0dfc07f9243ed550ce908`
- DTB e DTS do QEMU: [artefatos](m006-virtio-irq/)
- UARTs, comandos, versões e hashes de cada build: diretórios `block/`, `storage/`, `recovery/`, `recovery-rootfix-local/`, `network/` e `idle/`

## Perfil IRQ validado

Desde a revisão de 2026-12-16, a base PLIC e os pares de endereço/IRQ de
VirtIO são descobertos pelo DTB entregue em `a1` no boot RISC-V. O parser
verifica o cabeçalho, limites dos blocos, profundidade, células de endereço,
phandle do PLIC, contexto M-mode zero e quantidade de fontes. O perfil QEMU
encontrou oito dispositivos VirtIO. A implementação continua limitada ao
contexto M-mode do hart 0 e ao formato PLIC compatível com QEMU virt, sem
descoberta genérica de outros controladores ou topologias.

O DTB local gerado pelo QEMU informa PLIC em `0x0c000000`, 96 fontes e
interrupção externa M-mode do hart 0. O primeiro VirtIO-MMIO está em
`0x10001000` com fonte 1. O kernel associa os oito nós VirtIO encontrados aos
IDs anunciados pelo DTB, sem inferir o ID a partir do endereço. O PLIC usa
contexto M-mode do hart 0, prioridade, enable, threshold e claim/complete.

O serviço de armazenamento assíncrono e o driver VirtIO Net habilitam
notificações de fila e o roteador habilita `mie.MEIE`. O autoteste síncrono
de Block mantém notificações mascaradas. A matriz destrutiva de recuperação
também usa polling explícito enquanto exercita falhas injetadas antes de
habilitar interrupções globais. O perfil `storage-recovery-irq-selftest`
habilita depois o PLIC e notificações da fila; o harness exige IRQ recebida
com DMA ativo, poll adiado e sucesso do cliente runtime. Oito boots locais
passaram. Cada falha injetada ainda não é exercitada via IRQ. O serviço
assíncrono normal mantém IRQ ativa.
O trap externo faz
claim, lê e reconhece o status MMIO, registra a origem e faz complete no PLIC.
Ele não inspeciona o ring DMA, não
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
RDK_STORAGE_IRQ_SELFTEST=1 ./build.sh
RDK_EXPECT_STORAGE_IRQ=1 KERNEL_BIN="$PWD/kernel.bin" python3 scripts/test-storage-ipc.py --output-dir /tmp/storage-irq-proof
RDK_NET_IRQ_SELFTEST=1 ./build.sh
RDK_EXPECT_NET_IRQ=1 KERNEL_BIN="$PWD/kernel.bin" python3 scripts/test-network.py --serial-log /tmp/network-irq.uart
RDK_STORAGE_RECOVERY_SELFTEST=1 ./build.sh
KERNEL_BIN="$PWD/kernel.bin" python3 scripts/test-storage-recovery.py --output-dir /tmp/storage-recovery-irq-proof --repeat 8
./build.sh
./test-boot.sh 10
python3 scripts/test-idle.py --output-dir /tmp/idle-irq-proof
cargo test --locked -p rdk-kernel
```

O build normal mantém IRQs PLIC ativos no serviço assíncrono de armazenamento
e na rede. Os perfis `block-selftest` e `storage-recovery-selftest` suprimem
notificações de fila e usam polling. O recurso `storage-irq-selftest`
acrescenta o marcador de aceite; a CI executa as provas com discos temporários
descartáveis.

| Critério | Resultado observado | Evidência | Aprovado |
|---|---|---|---|
| Autoteste síncrono de Block | Leitura, escrita/flush, somente leitura, dispositivo sem FLUSH e persistência passaram com fila em polling | `block/*.uart` | Sim |
| IRQ recebida enquanto o kernel estava no idle M-mode | `RDK:M006:IRQ:VIRTIO_BLOCK:KERNEL:OK`, seguido de recuperação e resposta IPC | `storage-irq-rootfix/` | Sim |
| IRQ de VirtIO Net reconhecida | `RDK:M006:IRQ:VIRTIO_NET:OK`; DHCP, IPv4, IPv6, 8.290 respostas UDP, concorrência UDP sem perdas e quatro sessões TCP | `network/net-irq-current.uart` | Sim |
| Recuperação e revogação | Oito execuções locais e oito na CI passaram, incluindo payload malformado após revogação, negado antes do parser e sem DMA | `recovery-rootfix-local/` e `recovery-rootfix-ci-49535032938/` | Sim |
| Boot normal e isolamento | `test-boot.sh 10` passou | `normal-current/boot-normal.uart` | Sim |
| Repouso | CPU guest medida em 0,8% | `normal-current/cpu.json` e `normal-current/idle.uart` | Sim |
| Regressão de rede | UDP 128/128 sem perda, quatro TCP com 131072 bytes, IPv4, IPv6 link-local e xHCI | `network/m006-irq-network.uart` e `results.txt` | Sim |
| Testes unitários do kernel | 13 testes passaram | `cargo-test.txt` e `results.txt` | Sim |

## Falhas, segurança e recuperação

As CI `49435435217` e `49438680307` mostraram que o autoteste síncrono de Block
não deve exigir IRQ: a primeira não observou marcador no perfil somente
leitura e a segunda encontrou erro de dispositivo durante escrita/flush quando
IRQ estava ativa nesse caminho de polling. A validação foi separada: o
autoteste síncrono mantém supressão de IRQ; a prova real de Block exige IRQ no
serviço IPC assíncrono, com operação pendente e conclusão em idle M-mode.
As CI `49521554101` e `49526068522` falharam na suíte de recuperação. A segunda
recebeu status de payload malformado após revogação. A causa corrigida foi a
ordem de validação no serviço: o parser rodava antes da revalidação da
capability. Agora uma sessão revogada recebe negação antes de qualquer leitura
do payload. O selftest envia um cabeçalho deliberadamente malformado nesse
cenário, verifica status de negação e confirma que o contador de DMA não muda.
Oito execuções em discos separados passaram localmente. A CI `49535032938`
passou mais oito execuções em QEMU 8.2.2. Os oito UARTs contêm os marcadores de
negação e conclusão, sem erro de formato nem panic.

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

- O mapa PLIC e a associação dos IDs vêm do FDT, com contexto M-mode do hart
  0 validado para o perfil QEMU virt. Não há suporte genérico a outros
  controladores, contexts, topologias de hart ou placas físicas.
- A prova cobre VirtIO Block e Net em RV64 single-hart. xHCI, PCIe, SMP,
  interrupções em hardware físico, storm, hotplug e IRQ espúria injetada
  continuam pendentes.
- O poll por timer permanece como fallback. A prova não fecha a política de
  mascaramento, coalescência, quotas e diagnóstico de tempestades em geral.
- M006 e issues #13/#14 permanecem abertos. Esta entrega valida IRQs reais
  de Block e Net no perfil QEMU, além da conclusão adiada no idle M-mode, sem
  afirmar maturidade geral de IRQ.
