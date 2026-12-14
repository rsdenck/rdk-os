# VirtIO Block sem recurso FLUSH

- Marco / tarefa: M006, negociação e recusa de FLUSH não suportado
- Estado: Em validação
- Escopo: iniciar um dispositivo VirtIO Block gravável sem o recurso FLUSH e provar que a API recusa FLUSH sem submeter DMA
- Data da execução: 2026-12-14
- Ambiente: guest rdk-kernel em QEMU RV64
- QEMU: 7.2.22
- Disco: imagem raw temporária descartável de 4 MiB criada pelo script
- Kernel testado: SHA-256 `a4036dc891d95584d22df0a5b09548569a75d1641d2bad97906d2e41cacadaf6`
- Artefatos: [UART, comando, versão QEMU e hash](block-no-flush/)

## Reprodução

```bash
RDK_BLOCK_SELFTEST=1 ./build.sh
KERNEL_BIN="$PWD/kernel.bin" python3 scripts/test-block-io.py --output-dir /tmp/m006-block-no-flush
./build.sh
```

O caso `flush-unsupported` usa `cache=unsafe`, `config-wce=off` e
`write-cache=off`. O driver observa que FLUSH não foi negociado, inicializa o
dispositivo gravável e retorna `Unsupported` para FLUSH. O autoteste exige o
retorno antes de qualquer submissão e emite
`RDK:BLOCK:FLUSH:UNSUPPORTED:OK`. Os casos somente leitura, escrita com FLUSH,
leitura de retorno, 20 reutilizações da fila e persistência após novo boot
também passaram.

| Critério | Resultado observado | Evidência | Aprovado |
|---|---|---|---|
| Inicializar dispositivo gravável sem FLUSH | Boot e marcador `RDK:BOOT:OK` | `flush-unsupported.uart` | Sim |
| Recusar FLUSH não negociado | `RDK:BLOCK:FLUSH:UNSUPPORTED:OK` | `flush-unsupported.uart` | Sim |
| Não alterar o fluxo com FLUSH suportado | `RDK:BLOCK:WRITE:FLUSH:READ:OK` | `write-flush-read.uart` | Sim |
| Persistir setor em reinicialização QEMU | Conteúdo verificado pelo host e marcador de persistência | `restart.uart` e verificação do script | Sim |

## Falhas, segurança e recuperação

O teste não modifica disco do host: o script cria uma imagem temporária e a
remove ao terminar. O caminho sem FLUSH não tenta gravar nem simula
durabilidade. A falta do recurso impede explicitamente a operação FLUSH. O
teste confirma a recusa pelo contrato e pelo marcador, mas não mede perda de
energia nem durabilidade física.

## Limitações e decisão

- Evidência local do guest QEMU; ainda requer execução pela CI no commit desta
  alteração.
- IRQ, hotplug, hardware físico, carga prolongada e homologação PVE seguem
  pendentes no issue #14.
- Este resultado fecha apenas a validação de negociação e recusa de FLUSH sem
  suporte. Não conclui M006 nem o issue #14.
