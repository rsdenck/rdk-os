.section .text.entry,"ax"
.option norelax
.global _start
_start:
    la sp, stack_top
    la t0, unexpected
    csrw mtvec, t0
    tail load_and_test

# Only accept the exact access fault at the expected instruction and address.
# Inputs a0=code, a1=rodata, a2=data. Interrupts are disabled at reset.
.macro denied addr, cause
    li t0, \cause
    mv t1, \addr
    la t2, 2f
    la t3, trap
    .if \cause == 1
        mv t4, t1
    .else
        la t4, 1f
    .endif
    csrw mtvec, t3
1:
    .if \cause == 1
        jr t1
    .else
        sb zero, 0(t1)
    .endif
    j unexpected
2:
.endm

.balign 4
trap:
    csrr t5, mcause
    bne t5, t0, unexpected
    csrr t5, mtval
    bne t5, t1, unexpected
    csrr t5, mepc
    bne t5, t4, unexpected
    la t5, unexpected
    csrw mtvec, t5
    csrw mepc, t2
    mret

.balign 4
unexpected:
    tail fail

.global check_denials
check_denials:
    denied a0, 7
    denied a1, 7
    denied a1, 1
    denied a2, 1
    ret
