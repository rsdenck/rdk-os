# cli.S - cliente usuário M5
# a0 = handle_send_ping (SEND no endpoint ping)
# a1 = handle_nosend    (RECV-only no endpoint ping, para negação)
# a2 = handle_recv_pong (RECV no endpoint pong)
.section .rodata.user_cli, "a"
.option push
.option norelax
.balign 4
.global user_cli_start
.global user_cli_end
user_cli_start:
    addi sp, sp, -64
    mv s0, a0              # h_send_ping
    mv s1, a1              # h_nosend (deny)
    mv s3, a2              # h_recv_pong

    # send "ping"
    mv a0, s0
    lla a1, msg_ping
    li a2, 4
    li a7, 11              # SYSCALL_IPC_SEND
    ecall
    bnez a0, 5f

    lla a0, msg_send_ok
    li a1, 22
    li a7, 1
    ecall

    # tentativa de send no handle sem direito SEND -> deve falhar
    mv a0, s1
    lla a1, msg_ping
    li a2, 4
    li a7, 11
    ecall
    beqz a0, 6f            # se retornou 0, negação falhou

    lla a0, msg_deny_ok
    li a1, 22
    li a7, 1
    ecall

    # recv "pong"
1:
    mv a0, s3
    mv a1, sp
    li a2, 64
    li a7, 12              # SYSCALL_IPC_RECV
    ecall
    bltz a0, 2f
    li t3, 4
    bne a0, t3, 7f
    mv t0, sp
    lbu t1, 0(t0)
    li t2, 0x70            # p
    bne t1, t2, 7f
    lbu t1, 1(t0)
    li t2, 0x6f            # o
    bne t1, t2, 7f
    lbu t1, 2(t0)
    li t2, 0x6e            # n
    bne t1, t2, 7f
    lbu t1, 3(t0)
    li t2, 0x67            # g
    bne t1, t2, 7f

    lla a0, msg_pong_ok
    li a1, 22
    li a7, 1
    ecall
    li a7, 2
    ecall
2:
    li a7, 3               # yield
    ecall
    j 1b
5:
    lla a0, msg_send_fail
    li a1, 27
    li a7, 1
    ecall
    li a7, 2
    ecall
6:
    lla a0, msg_deny_fail
    li a1, 27
    li a7, 1
    ecall
    li a7, 2
    ecall
7:
    lla a0, msg_pong_bad
    li a1, 25
    li a7, 1
    ecall
    li a7, 2
    ecall

.balign 8
msg_ping:      .ascii "ping"
msg_send_ok:   .ascii "RDK:USER:CLI:SEND:OK\r\n"
msg_deny_ok:   .ascii "RDK:USER:CLI:DENY:OK\r\n"
msg_pong_ok:   .ascii "RDK:USER:CLI:PONG:OK\r\n"
msg_send_fail: .ascii "RDK:USER:CLI:SEND:FAIL\r\n\0"
msg_deny_fail: .ascii "RDK:USER:CLI:DENY:FAIL\r\n\0"
msg_pong_bad:  .ascii "RDK:USER:CLI:PONG:BAD\r\n\0\0\0"
user_cli_end:
.option pop
