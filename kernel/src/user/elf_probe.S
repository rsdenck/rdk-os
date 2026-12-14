.option norelax
.section .text,"ax"
.global _start
_start:
    mv s0, a0
    lla s1, constant
    lla s2, value
    lla s3, scratch
    # Verify initialized data, read-only data, BSS and context restoration.
    li a7, 3
    ecall
    ld t0, 0(s3)
    bnez t0, failed
    ld t0, 0(s1)
    ld t1, 0(s2)
    add t0, t0, t1
    sd t0, 0(s3)
    ld t1, 0(s3)
    li t2, 42
    bne t1, t2, failed
    lla t0, _start
    lbu t0, 0(t0)
    # A receive into the R segment must fail before handle lookup.
    li a0, 0
    mv a1, s1
    li a2, 1
    li a7, 12
    ecall
    li t0, -12
    bne a0, t0, failed
    # Three image pages leave seven heap pages plus both guards.
    li a0, 8
    li a7, 20
    ecall
    li t0, -1
    bne a0, t0, failed
    li a0, 7
    li a7, 20
    ecall
    li t0, 8192
    add t0, t0, s2
    bne a0, t0, failed
    sd s0, 0(a0)
    li a0, 7
    li a7, 21
    ecall
    bnez a0, failed
    lla a0, ok
    lla a1, ok_end
    sub a1, a1, a0
    li a7, 1
    ecall
    beqz s0, write_rx
    li t0, 1
    beq s0, t0, write_ro
    li t0, 2
    beq s0, t0, exec_ro
    li t0, 3
    beq s0, t0, exec_rw
    li t0, 0x80000000
    lbu t1, 0(t0)
    j failed
exec_rw:
    jr s2
write_rx:
    lla t0, _start
    sb zero, 0(t0)
    j failed
write_ro:
    sb zero, 0(s1)
    j failed
exec_ro:
    jr s1
failed:
    lla a0, bad
    lla a1, bad_end
    sub a1, a1, a0
    li a7, 1
    ecall
    li a7, 2
    ecall

.section .rodata,"a"
constant: .quad 40
ok: .ascii "RDK:M006:ELF:USER:OK\n"
ok_end:
bad: .ascii "RDK:M006:ELF:USER:FAIL\n"
bad_end:
.section .data,"aw"
value: .quad 2
.section .bss,"aw",@nobits
.balign 8
scratch: .space 8
