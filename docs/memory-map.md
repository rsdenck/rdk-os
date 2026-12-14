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
| Provas PMP e heap | `0x80700000` | `0x80750000` | Cinco processos |
| Provas ELF | `0x80780000` | `0x807D0000` | Cinco executáveis com endereços fixos |
| Alocação física | `0x807D0000` | `0x8FE00000` | Páginas de 4 KiB e blocos de 64 KiB |
| Reserva do DTB | `0x8FE00000` | `0x90000000` | Área excluída do alocador para a árvore de dispositivos do QEMU |

O kernel reserva a arena de endereços fixos, incluindo as lacunas entre as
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

Dois serviços, os clientes IPC e de armazenamento e a tarefa de preempção
usam blocos de 16 páginas contíguas alinhados em 64 KiB. O processo é dono
do bloco até a saída ou falha. A liberação limpa o conteúdo antes de
permitir a reutilização. O heap reduzido permanece reservado no bloco.

Cada árvore Sv39 inativa possui uma raiz e até 16 tabelas auxiliares,
com uma página por tabela. O dono dos dados mapeados mantém a responsabilidade
por sua liberação. O boot usa endereços físicos e PMP. A [prova de
reciclagem](evidence/cpu-memory.md) não ativa paginação via SATP.
