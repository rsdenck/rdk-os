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
| `2` | `SYSCALL_EXIT` |encerra o processo corrente | — |
| `3` | `SYSCALL_YIELD` | Cede a CPU (round-robin) | — |
| `10` | `SYSCALL_IPC_ENDPOINT_CREATE` | Cria endpoint IPC | `a0`=nome_ptr, `a1`=nome_len, `a2`=rights |
| `11` | `SYSCALL_IPC_SEND` | Envia mensagem para endpoint | `a0`=handle_id, `a1`=msg_ptr, `a2`=msg_len |
| `12` | `SYSCALL_IPC_RECV` | Recebe mensagem do endpoint | `a0`=handle_id, `a1`=buf_ptr, `a2`=buf_len |

### Retornos de Syscall

Em caso de sucesso, `a0` contém:
- `0` para operações que não retornam dados
- O número de bytes lidos/escritos para write/recv
- O handle criado para endpoint_create

Em caso de erro, `a0` contém um código de erro negativo (ex.: `-(IPCError)`) e o trap é retornado ao modo usuário com `stval`/`scause` preenchidos.

## Estrutura de TrapFrame

Definida em `kernel/src/proc.rs`, a estrutura salva todos os registradores durante um trap:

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
}
```

## Endereçamento de Memória

- **Kernel load address**: `0x80000000` (QEMU raw `-kernel`)
- **User init address**: `0x80400000` (`USER_INIT_ADDR`)
- **User svc address**: `0x80500000` (`USER_SVC_ADDR`)
- **User cli address**: `0x80600000` (`USER_CLI_ADDR`)
- **Stacks**:
  - `USER_INIT_STACK_TOP`: `0x80410000`
  - `USER_SVC_STACK_TOP`: `0x80510000`
  - `USER_CLI_STACK_TOP`: `0x80610000`
- **RAM range válida**: `0x80000000` a `0x90000000` (256MB)
- **Check de usuário**: `user_range_ok(ptr, len)` verifica que `ptr >= 0x8000_0000` e `ptr + len <= 0x9000_0000`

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
- `_kernel_trap_frame`: Frame de trap estático (256 bytes)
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
