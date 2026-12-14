# RDK OS - ABI (Application Binary Interface)

## Visão Geral
O RDK OS segue uma convenção de chamada M-mode para syscalls via `ecall`. O kernel roda em M-mode no QEMU virt, com entrada em `0x80000000` (binário raw). Este documento descreve a interface entre espaço de usuário e o microkernel.

## Registradores no Entry (Trap Frame)

Ao entrar em modo usuário via `mret`, os registradores devem estar configurados da seguinte forma (conforme definido em `kernel/src/start.S` e `kernel/src/main.rs`):

| Registrador | Significado | Valor Padrão |
|-------------|-------------|--------------|
| `a0`-`a7` | Argumentos de entrada/ saída | Depende da syscall |
| `sepc` | Programa counter para retorno | Endereço da syscall + 4 |
| `sstatus` | Status do supervisor | `0x80` (MPIE=1, MPP=U-mode) |
| `stval` | Valor do trap | Código do erro ou endereço |
| `scause` | Causa do trap | `0x8` (ECALL U-mode) ou código de trap |

## Syscalls Disponíveis

Todas as syscalls usam `ecall` com `a7` contendo o número da syscall.

### Numeração de Syscalls (M-mode)

| Número | Nome | Descrição | Argumentos |
|--------|------|-----------|------------|
| `1` | `SYSCALL_WRITE` | Escreve bytes na UART | `a0`=ptr, `a1`=len |
| `2` | `SYSCALL_EXIT` | Encerra o processo corrente | Nenhum |
| `3` | `SYSCALL_YIELD` | Cede a CPU (round-robin) | Nenhum |
| `10` | `SYSCALL_IPC_ENDPOINT_CREATE` | Cria endpoint IPC | `a0`=nome_ptr, `a1`=nome_len, `a2`=rights, `a3`=capacidade da fila (0 usa 1; máximo atual 4) |
| `11` | `SYSCALL_IPC_SEND` | Envia mensagem para endpoint | `a0`=handle_id, `a1`=msg_ptr, `a2`=msg_len |
| `12` | `SYSCALL_IPC_RECV` | Recebe mensagem; espera quando a fila está vazia | `a0`=handle_id, `a1`=buf_ptr, `a2`=buf_len |
| `13` | `SYSCALL_SERVICE_RESTART` | Supervisor solicita restart após receber evento | `a0`=service_pid; retorna novo PID, `0` se negado/falha ou `usize::MAX` enquanto o backoff está ativo |
| `14` | `SYSCALL_CAP_DELEGATE` | Concede a outro processo um subconjunto de direitos do handle | `a0`=source_handle, `a1`=target_pid, `a2`=rights; retorna handle no alvo ou `usize::MAX` |
| `15` | `SYSCALL_CAP_REVOKE` | Revoga handles derivados diretamente da capability fonte | `a0`=source_handle; retorna quantidade removida ou `usize::MAX` |
| `20` | `SYSCALL_HEAP_GROW` | Aloca páginas contíguas no heap do processo | `a0`=páginas; retorna endereço inicial ou `usize::MAX` |
| `21` | `SYSCALL_HEAP_SHRINK` | Libera páginas do final do heap | `a0`=páginas; retorna `0` ou `usize::MAX` |

O heap atual é uma arena contígua dentro da região física fixa do processo, com
até nove páginas de 4 KiB em imagens planas e sete nos ELFs de prova. Crescimento zera os bytes antes de habilitar
acesso U-mode. Redução limpa a cauda e a revoga no PMP. Uma página de guarda
separa heap, imagem executável e stack. Isso não fornece paginação virtual,
alocação física global ou recuperação de páginas para outros processos.

### Retornos de Syscall

Em caso de sucesso, `a0` contém:
- `0` para operações que não retornam dados
- O número de bytes lidos/escritos para write/recv
- O handle criado para endpoint_create

Para `write`, um buffer inválido retorna `usize::MAX` e o tamanho aceito é limitado a 4096 bytes. A criação de endpoint também usa `usize::MAX` para falhas. O envio IPC usa o valor positivo de `IPCError`. A recepção usa `usize::MAX - código` no erro.

Delegação exige `Delegate` na capability fonte, direitos concedidos não nulos
e subconjunto estrito de `Read`, `Write`, `Send` e `Receive`. A syscall rejeita
PID/handle fora de `u32`, bits de direito fora de `u8`, auto-delegação,
destinatário inexistente, escalada e direitos de administração. A capability
derivada não recebe `Delegate` ou `Revoke`; por isso a revogação é limitada a
uma geração. Revogar exige `Revoke` na fonte e remove todos os handles diretos
emitidos por aquela fonte. O encerramento do concedente também remove suas
concessões. Se um endpoint órfão perder seu último handle, o kernel o recolhe.

Cada endpoint mantém sua própria capacidade. Pedidos acima do máximo atual
são limitados a quatro mensagens; a fila retorna `QueueFull` quando alcança
a capacidade configurada. O consumidor drena mensagens em ordem FIFO.

Quando um serviço registrado falha, o kernel envia ao endpoint de eventos do
supervisor uma mensagem de oito bytes: `event_kind:u32` seguido de
`service_pid:u32`, ambos little-endian. `event_kind=1` solicita decisão de
restart ao init; `event_kind=2` informa que o limite configurado de tentativas
foi esgotado. O init reporta a exaustão e permanece ativo, mas não tenta
reiniciar o serviço. Somente o PID supervisor registrado pode solicitar
restart pela syscall 13; o kernel mantém a reconstrução do processo, dos
handles e dos endpoints. O limite é configurado por serviço; a prova QEMU
usa uma tentativa para o serviço ping/pong e duas para o segundo serviço.
Antes de cada tentativa permitida, o init recebe `usize::MAX` se o
backoff ainda não venceu e cede a CPU com `yield` (syscall 3). O kernel aplica
backoff exponencial usando `rdtime`: 100.000 ticks (10 ms no QEMU virt a 10 MHz)
para a primeira tentativa, dobrando por tentativa e limitado a 64 vezes a base.
O CLINT preempta tarefas U-mode no QEMU virt; a integração do backoff com
temporizadores independentes de plataforma permanece pendente.

### IPC receive e wake

`IPC_RECV` valida o handle, o direito `Receive` e todo o intervalo gravável
antes de consultar a fila. Se ela estiver vazia e o endpoint permanecer aberto,
o processo entra em `Blocked` associado ao endpoint; o PC salvo permanece no
`ecall`, para repetir a recepção sem perder argumentos quando acordar. Um envio
bem-sucedido acorda um único receptor. O encerramento do dono acorda todos os
receptores pendentes para que observem `EndpointClosed`. Tentativas inválidas,
fila cheia e endpoint inexistente não bloqueiam.

Se não houver processo pronto após um bloqueio ou saída, o escalonador restaura
um contexto idle M-mode com interrupções habilitadas. O timer continua a
preempção e o polling de rede; ao acordar um processo, a próxima interrupção
retorna diretamente ao contexto U-mode elegível.

### Encerramento de processos e endpoints

Na saída normal ou após uma exceção de usuário, o kernel limpa o slot
físico do processo, libera a entrada da tabela e descarta seus handles.
Os endpoints do processo deixam de ser encontrados por nome e recusam
novos envios. Receptores com handles já abertos podem consumir mensagens
pendentes. Após o esvaziamento, a recepção retorna `EndpointClosed`.
O kernel libera o endpoint quando o último handle desaparece.

`EndpointClosed` tem valor 12. `send` retorna 12 e `recv` retorna
`usize::MAX - 12`, conforme a convenção atual da ABI IPC.

O selftest do init em U-mode prova grant/revoke permitido, negação quando falta
`Delegate`, negação de ampliação `Send` para `Send|Receive`, revogação de uma
concessão e segunda revogação sem efeito. Ainda falta exercitar uma capability
concedida por um processo cliente real para operar um endpoint antes da
revogação, e expandir a revogação para capacidades delegáveis em árvore.

## Estrutura de TrapFrame

Definida em `kernel/src/proc.rs`, a estrutura salva os registradores inteiros durante um trap:

```rust
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct TrapFrame {
    pub ra: usize, pub sp: usize, pub gp: usize, pub tp: usize,
    pub t0: usize, pub t1: usize, pub t2: usize,
    pub s0: usize, pub s1: usize, pub s2: usize, pub s3: usize,
    pub s4: usize, pub s5: usize, pub s6: usize, pub s7: usize,
    pub s8: usize, pub s9: usize, pub s10: usize, pub s11: usize,
    pub a0: usize, pub a1: usize, pub a2: usize, pub a3: usize,
    pub a4: usize, pub a5: usize, pub a6: usize, pub a7: usize,
    pub sepc: usize, pub sstatus: usize, pub stval: usize, pub scause: usize,
    pub t3: usize, pub t4: usize, pub t5: usize, pub t6: usize,
}
```

## Endereçamento de Memória

- **Kernel load address**: `0x80000000` (QEMU raw `-kernel`)
- **User init address**: `0x80400000` (`USER_INIT_ADDR`)
- **User svc address**: `0x80500000` (`USER_SVC_ADDR`)
- **User cli address**: `0x80600000` (`USER_CLI_ADDR`)
- **ELFs de prova** de `0x80780000` até `0x807D0000` exclusivo.

Cada processo dispõe de 64 KiB. Imagens planas usam uma página RX.
ELFs estáticos usam três segmentos RX, R e RW. A entrada é a base do slot.
O heap e a stack são RW com guardas. As
syscalls validam o tamanho e a permissão do buffer inteiro. Uma exceção em U-mode encerra o processo e
cede a CPU a outro processo pronto. Veja o [mapa de memória](memory-map.md).

## Capabilities (Handles Rights)

Definidas em `kernel/src/proc.rs`:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum HandleRight {
    Read = 1,
    Write = 2,
    Send = 4,
    Receive = 8,
    Delegate = 16,
    Revoke = 32,
}

pub fn has_right(rights: u8, right: HandleRight) -> bool {
    rights & right as u8 != 0
}
```

## Endereços de Símbolos Externos

- `_initial_stack_space`: Base da stack inicial do kernel (32KB)
- `_kernel_trap_frame`: Frame de trap estático (280 bytes)
- `USER_INIT_ADDR`: `0x80400000` - Endereço onde o init usuário é carregado
- `USER_SVC_ADDR`: `0x80500000` - Endereço do serviço usuário
- `USER_CLI_ADDR`: `0x80600000` - Endereço do cliente usuário
- `ep_ping`, `ep_pong`: Endpoints IPC criados durante o boot

## Exemplos de Uso

### Write Syscall

```rust
// Argumentos: a0=ptr, a1=len
// Retorno: a0=nbytes escritos ou erro
// Syscall: ecall com a7=1
```

### IPC Send

```rust
// Argumentos: a0=handle_id, a1=msg_ptr, a2=msg_len
// Retorno: a0=0 (sucesso) ou err_code (falha)
// Syscall: ecall com a7=11
```

### Yield

```rust
// Sem argumentos
// Retorno: retorna ao scheduler
// Syscall: ecall com a7=3
```
