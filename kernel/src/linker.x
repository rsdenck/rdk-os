# Linker script para o kernel rdk-kernel (RISC-V 64, bare metal).
#
# Endereço de carregamento: 0x80000000 (QEMU virt, -bios none -kernel kernel.bin raw).
# Modo de privilégio de entrada: M-mode.
# Firmware: nenhum (carregamento direto pelo QEMU).
# Hart ativo: hart 0 (único, Marco 1).
#
# Símbolos exportados para o Rust: _edata, _ebss (limites do BSS),
# _initial_stack_space (base da stack inicial).

OUTPUT_ARCH(riscv)
ENTRY(_start)

SECTIONS
{
    /* QEMU virt (-bios none -kernel kernel.bin) carrega binário raw em 0x80000000. */
    . = 0x80000000;

    _kernel_start = .;

    /* .text.init vem primeiro: _start começa exatamente em 0x80000000,
       que é onde o QEMU -bios none -kernel (raw bin) inicia a execução. */
    .text.init : {
        *(.text.init)
    }

    /* Restante do código */
    .text : {
        *(.text.entry)
        *(.text .text.*)
    }

    /* Dados somente leitura */
    .rodata : {
        *(.rodata .rodata.*)
    }

    /* Dados inicializados */
    .data : {
        *(.data .data.*)
        _rdk_edata = .;
    }

    /* Dados não inicializados (BSS) */
    .bss : {
        *(.bss .bss.*)
        *(.bss.*)
        *(COMMON)
        _rdk_ebss = .;
    }

    _kernel_end = .;

    /DISCARD/ : {
        *(.eh_frame)
        *(.comment)
        *(.note.*)
    }
}
