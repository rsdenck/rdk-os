# RDKOS - Memory Map

## Visão Geral
O RDK OS é um microkernel bare-metal para RISC-V 64-bit, rodando em QEMU virt com `-bios none -kernel kernel.bin`. O binário raw é carregado em `0x80000000`. Este documento descreve o layout de memória do sistema.

## Layout de Memória Física

O endereço de carga do kernel é `0x80000000`. O endereçamento físico segue o modelo Sv39 com níveis PGD/PMD/PTE.

### Endereços Principais

| Símbolo | Endereço | Descrição |
|---------|----------|-----------|
| `_edata` | `0x8021adb4` | Início do segmento de dados inicializados |
| `_rdk_edata` | `0x8021adb4` | Alias para `_edata` |
| `_initial_stack_space` | `0x8021adb8` | Base da stack inicial do kernel (32KB) |
| `_kernel_start` | `0x80000000` | Início da seção de código do kernel |
| `_kernel_end` | Varies | Fim da seção de código do kernel |
| `_rdk_ebss` | `0x80225db8` | Fim da seção BSS |
| `_kernel_trap_frame` | `0x80225cb8` | Frame de trap estático (256 bytes) |

### Divisão de Espaço de Endereçamento

O kernel usa o modelo Sv39 onde:
- **Bits [62:39]**: Página Directory Global (PGD)
- **Bits [38:30]**: Página Medium Directory (PMD)
- **Bits [29:12]**: Página Table Entry (PTE)
- **Bits [11:0]**: Offset dentro da página (4KB)

### Áreas de Memória

| Área | Endereço Inicial | Endereço Final | Tamanho | Descrição |
|------|-----------------|----------------|---------|-----------|
| Kernel Code | `0x80000000` | `0x80200000` (aprox.) | ~2MB | Código do microkernel, .text, .rodata |
| Kernel Data | `0x80200000` | `0x80300000` (aprox.) | ~1MB | Dados inicializados (.data), BSS não inicializado |
| User Init | `0x80400000` | `0x80410000` | 64KB | Processo init em modo usuário, código + stack |
| User Svc | `0x80500000` | `0x80510000` | 64KB | Processo serviço em modo usuário |
| User CLI | `0x80600000` | `0x80610000` | 64KB | Processo cliente em modo usuário |
| Free RAM | `0x80800000` | `0x90000000` | 128MB | Área livre para alocação dinâmica |

### BSS e Dados Estáticos

- `_rdk_edata` marca o fim dos dados inicializados
- `_rdk_ebss` marca o fim da área BSS (zero-inicializada)
- O allocator `bump allocator` opera sobre `_initial_stack_space` (32KB) no início do segmento de dados

### Pagemapping Sv39 no Kernel

O kernel inicializa um bump allocator físico e estruturas de paginação Sv39 para:
- Mapear o segmento de kernel (`0x80000000` - `0x80300000`)
- Mapear as áreas de usuário (`0x80400000`, `0x80500000`, `0x80600000`)
- Permitir que o modo usuário acesse a RAM via PMP (setup_pmp_allow_all)

### PMP (Platform Memory Protection)

O kernel configura PMP para permitir execução U-mode:
- `pmpaddr0 = 0x3fffffffffffff` (cobre todo espaço de 64-bit relevante)
- `pmpcfg0 = 0x1f` (NAPOT, RWX - Read/Write/Execute)

Isso permite que o modo usuário faça fetch e acesso a dados na região `0x80000000` - `0x90000000`, mas não além disso sem mapeamento explícito.

## Endereços de Símbolos Importantes (do linker.x)

```rust
// Definidos em kernel/src/linker.x
_kernel_start = 0x80000000;  // Início do kernel
_edata = .;                  // Fim de dados inicializados
_rdk_edata = _edata;
_ebss = .;                   // Fim de BSS
_rdk_ebss = .;               // Alias
_kernel_end = .;             // Fim do kernel
_initial_stack_space = .;    // 32KB de stack inicial
```

## Endereços de Usuário (definidos em main.rs)

```rust
const USER_INIT_ADDR: usize = 0x8040_0000;   // Endereço do init usuário
const USER_INIT_STACK_TOP: usize = 0x8041_0000; // Topo da stack do init
const USER_SVC_ADDR: usize = 0x8050_0000;       // Endereço do serviço
const USER_SVC_STACK_TOP: usize = 0x8051_0000;  // Topo da stack do serviço
const USER_CLI_ADDR: usize = 0x8060_0000;       // Endereço do cliente
const USER_CLI_STACK_TOP: usize = 0x8061_0000;  // Topo da stack do cliente
```

## Check de Acesso de Usuário

Funções auxiliares em `kernel/src/main.rs`:

```rust
fn user_range_ok(ptr: usize, len: usize) -> bool {
    if len == 0 { return true; }
    let end = match ptr.checked_add(len) {
        Some(v) => v,
        None => return false,
    };
    // RAM do QEMU virt: 0x80000000 .. 0x90000000 (256MB)
    ptr >= 0x8000_0000 && end <= 0x9000_0000
}

fn user_buf_ok(ptr: usize, len: usize, max: usize) -> bool {
    len <= max && user_range_ok(ptr, len)
}
```

Essas funções são usadas nas syscalls `send`/`recv` para validar ponteiros e limites de buffer de usuário antes de acessar memória.

## Exemplos de Endereçamento

```rust
// Acessar string do init usuário
let string_ptr = USER_INIT_ADDR as *const u8;
// Verificar se ponteiro está na região de usuário
if user_range_ok(USER_INIT_ADDR as usize, 32) {
    // É seguro ler até 32 bytes a partir de USER_INIT_ADDR
}
```
