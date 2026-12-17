.section .rodata.user_storage_peer, "a"
.option push
.option norelax
.balign 4
.global user_storage_peer_start
.global user_storage_peer_end
user_storage_peer_start:
    addi sp, sp, -192
    mv s0, a0
.ifdef RDK_STORAGE_PEER_ROUNDS
    li s1, RDK_STORAGE_PEER_ROUNDS
.else
    li s1, 40
.endif
peer_loop:
    li t0, 1
    sd t0, 0(sp)
    sd zero, 8(sp)
    mv a0, s0
    mv a1, sp
    li a2, 16
    li a7, 11
    ecall
    bnez a0, peer_fail
    # One reserved response per session: a second submission must backpressure.
    mv a0, s0
    mv a1, sp
    li a2, 16
    li a7, 11
    ecall
    li t0, 9
    bne a0, t0, peer_fail
    mv a0, s0
    addi a1, sp, 32
    li a2, 81
    li a7, 12
    ecall
    li t0, 81
    beq a0, t0, peer_success
    li t0, 1
    bne a0, t0, peer_fail
    lbu t0, 32(sp)
    li t1, 6
    beq t0, t1, peer_loop
    li t1, 4
    bne t0, t1, peer_fail
    j peer_exit
peer_success:
    lbu t0, 32(sp)
    bnez t0, peer_fail
    addi s1, s1, -1
    bnez s1, peer_loop
.ifdef RDK_STORAGE_PEER_ROUNDS
    lla a0, peer_soak_ok
    lla a1, peer_soak_ok_end
    sub a1, a1, a0
    li a7, 1
    ecall
.endif
    lla a0, peer_ok
    lla a1, peer_ok_end
    sub a1, a1, a0
    li a7, 1
    ecall
    j peer_exit
peer_fail:
    lla a0, peer_bad
    lla a1, peer_bad_end
    sub a1, a1, a0
    li a7, 1
    ecall
peer_exit:
    li a7, 2
    ecall
    j peer_exit
peer_ok: .ascii "RDK:STORAGE:PEER:CONCURRENT:OK\r\n"
peer_ok_end:
.ifdef RDK_STORAGE_PEER_ROUNDS
.if RDK_STORAGE_PEER_ROUNDS == 10000
peer_soak_ok: .ascii "RDK:STORAGE:PEER:SOAK:10000:OK\r\n"
.else
peer_soak_ok: .ascii "RDK:STORAGE:PEER:SOAK:1024:OK\r\n"
.endif
peer_soak_ok_end:
.endif
peer_bad: .ascii "RDK:STORAGE:USER:FAIL:PEER\r\n"
peer_bad_end:
user_storage_peer_end:
.option pop
