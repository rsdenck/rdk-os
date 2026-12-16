# Dependência de Smepmp para proteger o kernel M-mode

- Marco e tarefa: M006, W^X do kernel durante operação
- Estado: análise de viabilidade concluída, implementação guest ainda pendente
- Data: 2026-12-16
- Ambiente: QEMU 7.2.22, modelo `rv64`, boot `-bios none`
- Evidência: comandos e limitações abaixo

## Resultado arquitetural

O rdk-kernel executa em M-mode e entra em U-mode para os processos. A
especificação base de PMP oferece duas políticas para uma região correspondente:
uma regra travada, aplicada a M-mode e U-mode, ou uma regra destravada, aplicada
a U-mode e ignorada por M-mode. Portanto a regra base não oferece ao mesmo
tempo negação de leitura do kernel em U-mode e bloqueio de escrita em M-mode.
Essa limitação é descrita na seção de threat model da
[especificação privilegiada RISC-V](https://docs.riscv.org/reference/isa/priv/machine.html).

Smepmp acrescenta `mseccfg.MML`, que permite regras exclusivas de M-mode e
regras separadas para S/U-mode. O mesmo manual define MML como sticky. Não é
seguro escrever MML como teste exploratório: depois de ativado, só reset do
PMP pode removê-lo e as regras precisam ser configuradas na ordem correta.

## Verificação do ambiente disponível

QEMU 7.2.22 não aceita a propriedade `smepmp` no modelo configurado pelo
projeto:

```text
$ timeout 1s qemu-system-riscv64 -machine virt -cpu rv64,smepmp=true -m 256M -bios none -kernel kernel.bin -display none -monitor none -S
qemu-system-riscv64: can't apply global rv64-riscv-cpu.smepmp=true: Property 'rv64-riscv-cpu.smepmp' not found

$ timeout 1s qemu-system-riscv64 -machine virt -cpu max,smepmp=true -m 256M -bios none -kernel kernel.bin -display none -monitor none -S
qemu-system-riscv64: unable to find CPU model 'max'
```

A presença de nomes `mseccfg` no binário não prova que o CPU `rv64` habilite
Smepmp ou MML. O kernel não escreve `mseccfg` e não declara W^X M-mode como
concluído com base neste ambiente.

## Critério para fechar a tarefa

1. Disponibilizar um CPU guest ou hardware que exponha Smepmp e uma forma
   confiável de determinar que MML está ativo antes da primeira regra.
2. Configurar regras M-mode de texto RX, dados RW e regiões não usadas
   negadas. Configurar separadamente U-mode para negar todo o kernel e manter
   permissões de processo por ELF.
3. Preservar o acesso necessário a UART, CLINT, PLIC, VirtIO e DMA.
4. Validar faults de escrita em texto, escrita em rodata, execução em dados,
   leitura do kernel em U-mode, IPC e rede após várias trocas de contexto.
5. Executar o mesmo critério em um segundo perfil compatível e registrar os
   limites de hardware.

Até esses critérios serem observados, W^X do kernel em operação, SMP e
homologação em hardware permanecem pendentes no issue #24 e no M006.
