# svc.S - serviço usuário M5: recebe "ping" no ep_ping, responde "pong" no ep_pong
# a0 = handle_recv (RECV no endpoint ping)
# a1 = handle_send (SEND no endpoint pong)
.section .rodata.user_svc, "a"
.option push
.option norelax
.balign 4
.global user_svc_start
.global user_svc_end
user_svc_start:
    addi sp, sp, -64
    mv s0, a0              # h_recv_ping
    mv s1, a1              # h_send_pong
    mv s2, a2              # generation: first faults immediately, restart faults after pong
    beqz a2, 1f            # restarted generation runs normally
    # First generation intentionally faults to prove supervisor recovery.
    li t0, 0
    ld t1, 0(t0)
1:
    # recv(handle, buf, 64)
    mv a0, s0
    mv a1, sp
    li a2, 64
    li a7, 12              # SYSCALL_IPC_RECV
    ecall
    bltz a0, 2f            # vazio/erro -> yield
    # valida "ping" (4 bytes)
    li t3, 4
    bne a0, t3, 3f
    mv t0, sp
    lbu t1, 0(t0)
    li t2, 0x70            # 'p'
    bne t1, t2, 3f
    lbu t1, 1(t0)
    li t2, 0x69            # 'i'
    bne t1, t2, 3f
    lbu t1, 2(t0)
    li t2, 0x6e            # 'n'
    bne t1, t2, 3f
    lbu t1, 3(t0)
    li t2, 0x67            # 'g'
    bne t1, t2, 3f

    # print recv ok
    lla a0, msg_recv
    li a1, 22
    li a7, 1
    ecall

    # send "pong"
    mv a0, s1
    lla a1, msg_pong
    li a2, 4
    li a7, 11              # SYSCALL_IPC_SEND
    ecall
    bnez a0, 4f

    # print send ok
    lla a0, msg_send
    li a1, 22
    li a7, 1
    ecall

    # Fault a second time after delivering the reply. The one-restart budget
    # must be exhausted and reported to init instead of restarting in a loop.
    beqz s2, 5f

    li a7, 2               # exit
    ecall
2:
    li a7, 3               # yield
    ecall
    j 1b
3:
    lla a0, msg_bad
    li a1, 20
    li a7, 1
    ecall
    li a7, 2
    ecall
4:
    lla a0, msg_sfail
    li a1, 27
    li a7, 1
    ecall
    li a7, 2
    ecall
5:
    li t0, 0
    ld t1, 0(t0)           # intentional second fault: supervisor must report exhaustion

.balign 8
msg_recv:  .ascii "RDK:USER:SVC:RECV:OK\r\n"
msg_send:  .ascii "RDK:USER:SVC:SEND:OK\r\n"
msg_pong:  .ascii "pong"
msg_bad:   .ascii "RDK:USER:SVC:BAD\r\n\0\0"
msg_sfail: .ascii "RDK:USER:SVC:SEND:FAIL\r\n\0"
user_svc_end:
.option pop
