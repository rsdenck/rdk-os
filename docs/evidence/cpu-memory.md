# M006 | CPU em repouso e recuperação de memória

Validação local em 14/12/2026 no RDK OS, QEMU virt RV64, um hart,
256 MiB, sem BIOS. Host Linux, QEMU 7.2.22 e rustc 1.97.1.
[Ambiente e ELF](cpu-memory/environment.txt). Revisão integrada testada
`7a4dd4b6ed594527081d88e2a28fb80896fc326a6286c16a310eb0b5713d691d`,
com a correção de CPU
`0e2c98d1e59202a10d22244d0efd81030cf1c0972a08d5f6932b6e2898486f20`.
Referência anterior
`b941924d87bf2c12f8c602fff2a98983ffafbef83bd58d014a07ccceac1139ef`.

## Prova funcional

O teste aguarda PONG e as duas notificações de esgotamento dos reinícios.
No perfil normal, o escalonador encerra a tarefa sem yield depois da primeira
preempção com troca de processo. Quando todos estão bloqueados, o hart
aguarda interrupções com WFI. O CLINT continua acionando o polling.
O teste sem rede nem disco soma o tempo de CPU do processo QEMU em
`/proc/PID/stat` durante cinco segundos e divide pelo tempo monotônico.
100% equivale a um núcleo do host. Há arredondamento em ticks e o QEMU
pode ter mais de uma thread. O limite de 30% na CI detecta regressões
grosseiras em runners compartilhados. A medição não determina o uso
interno de CPU de cada processo no guest.

| Critério | Esperado | Observado | Evidência | Resultado |
|---|---|---|---|---|
| Repouso | Cessar consumo contínuo e manter timer | 100,2% antes, 0,8% depois. Cinco repetições adicionais de 0,6% a 0,8%. | [Antes](cpu-memory/before.json), [depois](cpu-memory/after.json), [repetições](cpu-memory/repeat.json), [UART anterior](cpu-memory/before.uart) e [atual](cpu-memory/after.uart) | Passou |
| Processos | Devolver todos os blocos dinâmicos | 80 páginas de 4 KiB no boot. Zero após saída, falhas e reinícios, nas interrupções de repouso 10 e 200. | [Raw](cpu-memory/boot-raw.uart) e [ELF](cpu-memory/boot-elf.uart) | Passou |
| Reutilização | Novo PID, mesmo bloco limpo | 65 ciclos em M-mode, sentinelas do heap e stack zeradas após a saída, contador restaurado a cada ciclo | [SLOT_REUSE](cpu-memory/after.uart) | Passou |
| Sv39 inativo | Traduzir três endereços com VPN0 igual e liberar tabelas | 64 ciclos de árvores de kernel e usuário. Falha por limite sem instalação parcial, seguida de mapeamento válido. | [SV39](cpu-memory/after.uart) | Passou |
| Rede VirtIO | Echo íntegro em repouso e com tarefa contínua | 297 e 298 respostas UDP em 3 s, respectivamente. Quatro conexões TCP com 32.768 bytes no total em cada execução. IPv6 link-local e xHCI passaram. | [Normal](cpu-memory/network.uart) e [estresse](cpu-memory/stress.uart) | Passou |
| Armazenamento | Concorrência, recuperação e liberação | Cliente sem direito recusado. Timeout recuperado, escrita, flush e leitura em dois boots. Conteúdo conferido pelo host e zero páginas dinâmicas nos dois boots. | [Primeiro](cpu-memory/storage.uart) e [segundo](cpu-memory/restart.uart) | Passou |
| Falhas de I/O | Evitar replay de resultado incerto, limitar recuperação | Injeções durante o boot com o poll real. Reset recusado e orçamento esgotado deixam o serviço offline. | [Matriz](cpu-memory/recovery.uart) | Passou |

Os JSONs de CPU registram SHA-256 dos binários normais. As UARTs preservam
a saída com finais de linha normalizados. Os hashes dos builds de teste são

| Variante | SHA-256 de kernel.bin |
|---|---|
| spin-stress | `5a64f5a1595aa14535080da4eb9fdf766e9a63e410387d1060804399dc3ce4c1` |
| storage-selftest | `3b73d4fd76b17ee51dfdb718d20e3e220c2af3dff88451abf22bcd68c1619864` |
| storage-recovery-selftest | `8599af63f3e2933a9f06f6f94460f0c324b6778399b97bd53135eb77bc39d39c` |

## Reprodução

Usar os pré-requisitos do build RV64. Para comparar, gerar o kernel de
referência em uma cópia separada de b941924 com `./build.sh` e guardar
o binário em `/tmp/before.bin`. Rodar o teste da revisão nova com
`python3 scripts/test-idle.py --baseline --kernel /tmp/before.bin --output-dir /tmp/before`.
O modo baseline dispensa os marcadores novos e o limite de CPU.

```bash
cargo test --locked -p rdk-kernel
./build.sh
./test-boot.sh 10
KERNEL_BIN=target/riscv64gc-unknown-none-elf/release/rdk-kernel LOG_FILE=/tmp/boot-elf.uart ./test-boot.sh 10
python3 scripts/test-elf-permissions.py --output-dir /tmp/elf-proof
python3 scripts/test-idle.py --output-dir /tmp/idle
python3 scripts/test-network.py --serial-log /tmp/network.uart
RDK_SPIN_STRESS=1 ./build.sh
python3 scripts/test-network.py --serial-log /tmp/stress.uart
grep -F RDK:M006:SPIN:STRESS /tmp/stress.uart
RDK_STORAGE_SELFTEST=1 ./build.sh
python3 scripts/test-storage-ipc.py --output-dir /tmp/ipc
RDK_STORAGE_RECOVERY_SELFTEST=1 ./build.sh
python3 scripts/test-storage-recovery.py --output-dir /tmp/recovery
./build.sh
```

Os scripts encerram as VMs e removem os discos temporários assinados.
Nunca conectar discos reais aos builds de teste. O último build restaura
o perfil comum. A CI preserva `idle-proof`, `rdk-boot-logs`, `elf-proof`,
`rdk-guest-uart` e `block-proof`.

## Falhas, segurança e decisão de engenharia

Os 12 testes Rust passaram, incluindo 128 ciclos de pressão, fragmentação,
exaustão e recuperação num bitmap pequeno. Os 14 cenários do firmware ELF passaram.
O alocador anterior não devolvia páginas na via experimental Sv39.
Não foi observado crescimento contínuo de RAM no boot anterior.
Agora o proprietário de cada bloco limpa os bytes antes de devolver a
reserva. A prova de tradução rejeita sobreposição virtual e escrita com
execução. O isolamento ativo continua a cargo do PMP.

A revisão técnica local aprova os cenários acima no QEMU.
O [problema de CPU](https://github.com/rsdenck/rdk-os/issues/25)
foi reproduzido e corrigido. O [ciclo de memória](https://github.com/rsdenck/rdk-os/issues/10)
segue com validação parcial. O contador exclui kernel, init, buffers
estáticos e executáveis com endereço fixo. O heap mantém o bloco de 64 KiB
até a saída. Não houve ativação de SATP, pressão física global durante o
reinício, teste prolongado de fragmentação, SMP ou homologação no PVE.
A regressão de repouso não mede o custo dos autotestes no boot.
M006 permanece em andamento.
