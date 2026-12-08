.section .text
.globl context_save
.type context_save, @function

context_save:
    # a0 = ponteiro para TrapFrame
    sd ra, 0(a0)
    sd sp, 8(a0)
    sd gp, 16(a0)
    sd tp, 24(a0)
    sd t0, 32(a0)
    sd t1, 40(a0)
    sd t2, 48(a0)
    sd s0, 56(a0)
    sd s1, 64(a0)
    sd s2, 72(a0)
    sd s3, 80(a0)
    sd s4, 88(a0)
    sd s5, 96(a0)
    sd s6, 104(a0)
    sd s7, 112(a0)
    sd s8, 120(a0)
    sd s9, 128(a0)
    sd s10, 136(a0)
    sd s11, 144(a0)
    sd a0, 152(a0)
    sd a1, 160(a0)
    sd a2, 168(a0)
    sd a3, 176(a0)
    sd a4, 184(a0)
    sd a5, 192(a0)
    sd a6, 200(a0)
    sd a7, 208(a0)
    csrr t0, sepc
    sd t0, 216(a0)
    csrr t0, sstatus
    sd t0, 224(a0)
    csrr t0, stval
    sd t0, 232(a0)
    csrr t0, scause
    sd t0, 240(a0)
    ret