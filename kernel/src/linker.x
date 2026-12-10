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

/* Preserve a non-writable executable image in the ELF used for distribution. */
PHDRS
{
    text PT_LOAD FLAGS(5); /* R + X */
    rodata PT_LOAD FLAGS(4); /* R */
    data PT_LOAD FLAGS(6); /* R + W */
}

SECTIONS
{
    /* QEMU virt (-bios none -kernel kernel.bin) carrega binário raw em 0x80000000. */
    . = 0x80000000;

    _kernel_start = .;

    /* .text.init vem primeiro: _start começa exatamente em 0x80000000,
       que é onde o QEMU -bios none -kernel (raw bin) inicia a execução. */
    .text.init : {
        *(.text.init)
    } :text

    /* Restante do código */
    .text : {
        *(.text.entry)
        *(.text .text.*)
    } :text

    . = ALIGN(0x1000);

    /* Dados somente leitura */
    .rodata : {
        *(.rodata .rodata.*)
        *(.srodata .srodata.*)
    } :rodata

    /* Keep writable bytes on a different page from executable/read-only data. */
    . = ALIGN(0x1000);

    /* Dados inicializados */
    .data : {
        *(.data .data.*)
        *(.sdata .sdata.*)
        _rdk_edata = .;
    } :data

    /* Dados não inicializados (BSS) */
    .bss ALIGN(16) (NOLOAD) : {
        _rdk_bss_start = .;
        *(.bss .bss.*)
        *(.bss.*)
        *(.sbss .sbss.*)
        *(COMMON)
        . = ALIGN(16);
        _rdk_bss_end = .;
        _rdk_ebss = .;
    } :data

    _kernel_end = .;

    /DISCARD/ : {
        *(.eh_frame)
        *(.comment)
        *(.note.*)
    }
}
