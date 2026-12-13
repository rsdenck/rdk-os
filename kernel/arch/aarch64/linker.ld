ENTRY(_start)
PHDRS { text PT_LOAD FLAGS(5); data PT_LOAD FLAGS(6); }
SECTIONS {
  . = 0x40080000;
  .text : { KEEP(*(.text.boot)) *(.text*) } :text
  . = ALIGN(4096);
  .bss (NOLOAD) : { bss_start = .; *(.bss*) . = ALIGN(16); bss_end = .; } :data
}
