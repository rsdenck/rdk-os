# RDK OS · Mapa de memória

O kernel M-mode inicia em QEMU virt com 256 MiB de RAM e é carregado
em `0x80000000`. Os limites de código, dados e BSS são definidos por
`kernel/src/linker.x` e variam com o build.

No ELF distribuível, código fica em LOAD RX, literais e imagens de apps em
LOAD R, e dados/BSS em LOAD RW, com alinhamento de página entre os segmentos.
`build.sh` valida as três classes e rejeita LOAD RWX. O `_start` limpa o
intervalo BSS antes de usar a stack ou estado global. A CI testa boot raw e ELF.
O [firmware de prova](evidence/elf-permissions.md) aplica os flags em
uma VM isolada. O boot direto do QEMU mantém o kernel em M-mode com
acesso amplo. Os processos usam PMP programado pelo kernel.

| Região | Início | Fim exclusivo | Uso |
|---|---:|---:|---|
| Imagem do kernel | `0x80000000` | `_kernel_end` | Código, dados, BSS e stack de 32 KiB |
| Init | `0x80400000` | `0x80410000` | Imagem e stack do init |
| Serviço IPC | `0x80500000` | `0x80510000` | Imagem e stack do serviço |
| Cliente IPC | `0x80600000` | `0x80610000` | Imagem e stack do cliente |
| Provas PMP e heap | `0x80700000` | `0x80750000` | Cinco processos |
| Provas ELF | `0x80780000` | `0x807D0000` | Cinco executáveis com endereços fixos |
| Segundo serviço | `0x80800000` | `0x80810000` | Supervisão |
| Preempção | `0x80900000` | `0x80910000` | Tarefa sem yield |
| Cliente de armazenamento | `0x80A00000` | `0x80A10000` | IPC |
| Alocação física | `0x80A10000` | `0x90000000` | Páginas de 4 KiB do bump allocator |

O kernel reserva a arena de processos, incluindo as lacunas entre as
regiões, e verifica durante o boot que a imagem do kernel termina antes
do primeiro slot de usuário.

## Proteção física

Cada processo recebe um slot físico alinhado de 64 KiB. Na troca de
contexto, o kernel programa os limites PMP em modo TOR para o processo
selecionado. Imagens planas têm uma página RX. Os ELFs de teste usam
três páginas consecutivas RX, R e RW. A stack RW ocupa os 16 KiB finais.
O heap RW começa após uma página de guarda e termina pelo menos uma
página antes da stack. Cresce até nove páginas nas imagens planas e sete
nos ELFs atuais. O restante do slot fica inacessível ao usuário.

A validação dos buffers inclui overflow e permissões de toda a região.
O teste exige que IPC recuse destinos RX e R. Acesso direto proibido gera
exceção e encerra o processo. Os demais completam o fluxo IPC.

As estruturas Sv39 permanecem disponíveis como base de desenvolvimento.
O boot atual usa endereços físicos e PMP. Paginação por processo e
recuperação de memória no ciclo de vida continuam pendentes.
