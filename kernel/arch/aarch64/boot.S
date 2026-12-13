// AArch64 early boot proof for QEMU virt (PL011). Not a userspace kernel yet.
.section .text.boot, "ax"
.global _start
_start:
    msr daifset, #15
    mrs x0, mpidr_el1
    and x0, x0, #0xff
    cbnz x0, parked
    ldr x0, =stack_top
    mov sp, x0
    ldr x0, =bss_start
    ldr x1, =bss_end
zero_bss:
    cmp x0, x1
    b.hs bss_ready
    str xzr, [x0], #8
    b zero_bss
bss_ready:
    ldr x0, =bss_probe
    ldr x1, [x0]
    cbnz x1, parked
    ldr x1, =0x09000000
    adr x2, message
next_char:
    ldrb w3, [x2], #1
    cbz w3, parked
wait_tx:
    ldr w4, [x1, #0x18]
    tbnz w4, #5, wait_tx
    str w3, [x1]
    b next_char
parked:
    wfe
    b parked
message: .asciz "RDK:AARCH64:EARLY_BOOT:OK\r\n"
.section .bss, "aw", %nobits
.balign 16
bss_probe: .skip 8
.balign 16
stack_bottom: .skip 32768
stack_top:
