# RDK OS · Mapa de memória

O kernel M-mode inicia em QEMU virt com 256 MiB de RAM e é carregado
em `0x80000000`. Os limites de código, dados e BSS são definidos por
`kernel/src/linker.x` e variam com o build.

| Região | Início | Fim exclusivo | Uso |
|---|---:|---:|---|
| Imagem do kernel | `0x80000000` | `_kernel_end` | Código, dados, BSS e stack de 32 KiB |
| Init | `0x80400000` | `0x80410000` | Imagem e stack do init |
| Serviço IPC | `0x80500000` | `0x80510000` | Imagem e stack do serviço |
| Cliente IPC | `0x80600000` | `0x80610000` | Imagem e stack do cliente |
| Provas de isolamento | `0x80700000` | `0x80730000` | Três processos de regressão PMP |
| Alocação física | `0x80730000` | `0x90000000` | Páginas de 4 KiB do bump allocator |

O kernel reserva a arena de processos, incluindo as lacunas entre as
regiões, e verifica durante o boot que a imagem do kernel termina antes
do primeiro slot de usuário.

## Proteção física

Cada processo recebe um slot físico alinhado de 64 KiB. Na troca de
contexto, o kernel programa os limites PMP em modo TOR para o processo
selecionado. A primeira página de 4 KiB é RX para código e literais.
Os últimos 16 KiB formam a stack RW, sem execução. Os 44 KiB entre
essas regiões são inacessíveis em U-mode, assim como o resto do mapa
físico. O kernel continua acessando a memória em M-mode.

As syscalls validam todo o buffer, incluindo overflow de endereço.
As entradas podem ler a imagem ou a stack. Os destinos de IPC precisam
estar na região gravável. A prova de boot exige a rejeição de ponteiro
estrangeiro, de um buffer que cruza o limite da stack e de um destino
IPC em código. Em hardware, comprova falhas distintas de leitura
fora do slot, escrita no código e execução na stack. O kernel encerra
os três processos de teste, e os demais completam o fluxo IPC.

As estruturas Sv39 permanecem disponíveis como base de desenvolvimento.
O boot atual usa endereços físicos e PMP. Paginação por processo e
recuperação de memória no ciclo de vida continuam pendentes.
