OUTPUT_ARCH(riscv)
ENTRY(_start)
PHDRS {
    code PT_LOAD FLAGS(5);
    constant PT_LOAD FLAGS(4);
    data PT_LOAD FLAGS(6);
}
SECTIONS {
    . = slot;
    .text : { *(.text) } :code
    . = ALIGN(4096);
    .rodata : { *(.rodata) } :constant
    . = ALIGN(4096);
    .data : { *(.data) } :data
    .bss (NOLOAD) : { *(.bss) } :data
}
