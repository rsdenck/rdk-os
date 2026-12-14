OUTPUT_ARCH(riscv)
ENTRY(_start)
SECTIONS {
    /* Separate from the kernel destination [0x80000000, 0x80400000). */
    . = 0x81000000;
    .text : { KEEP(*(.text.entry)) *(.text .text.*) }
    .rodata : { *(.rodata .rodata.*) }
    .data : { *(.data .data.* .sdata .sdata.*) }
    .bss (NOLOAD) : { *(.bss .bss.* .sbss .sbss.*) }
    . = ALIGN(16);
    . += 0x10000;
    stack_top = .;
    ASSERT(stack_top < 0x82000000, "loader overlaps ELF input")
}
