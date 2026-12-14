# cli.S - cliente usuário M5
# a0 = handle_send_ping (SEND no endpoint ping)
# a1 = handle_nosend    (RECV-only no endpoint ping, para negação)
# a2 = handle_recv_pong (RECV no endpoint pong)
# a3 = PID do serviço para provar que cliente não pode solicitar restart
# a4 = handle de recepção do teste de delegação de capability
.section .rodata.user_cli, "a"
.option push
.option norelax
.balign 4
.global user_cli_start
.global user_cli_end
user_cli_start:
    addi sp, sp, -192
    mv s0, a0              # h_send_ping
    mv s1, a1              # h_nosend (deny)
    mv s3, a2              # h_recv_pong
    mv s2, a3              # service PID
    mv s4, a4              # capability-test receive handle
    mv s6, a5              # send handle de confirmação ao init

    mv s8, a7
    mv s7, a6              # private storage session capability
    # Write through a read-only session must return denial.
    li t0, 2
    sd t0, 64(sp)
    sd zero, 72(sp)
    mv a0, s7
    addi a1, sp, 64
    li a2, 16
    li a7, 11
    ecall
    bnez a0, storage_fail
    mv a0, s7
    addi a1, sp, 80
    li a2, 81
    li a7, 12
    ecall
    li t0, 1
    bne a0, t0, storage_fail
    lbu t1, 80(sp)
    bne t1, t0, storage_fail
    lla a0, storage_deny
    lla a1, storage_deny_end
    sub a1, a1, a0
    li a7, 1
    ecall
storage_initial_read:
    # Read sector zero: expect real data or explicit device-unavailable.
    li t0, 1
    sd t0, 64(sp)
    mv a0, s7
    addi a1, sp, 64
    li a2, 16
    li a7, 11
    ecall
    bnez a0, storage_fail
    mv a0, s7
    addi a1, sp, 80
    li a2, 81
    li a7, 12
    ecall
    li t0, 81
    bne a0, t0, storage_unavailable
    lbu t0, 80(sp)
    bnez t0, storage_fail
    lla a0, storage_read
    lla a1, storage_read_end
    sub a1, a1, a0
    li a7, 1
    ecall
    j storage_done
storage_unavailable:
    li t0, 1
    bne a0, t0, storage_fail
    lbu t0, 80(sp)
    li t1, 6
    beq t0, t1, storage_initial_read
    li t1, 4
    bne t0, t1, storage_fail
    j storage_done
storage_fail:
    lla a0, storage_error
    lla a1, storage_error_end
    sub a1, a1, a0
    li a7, 1
    ecall
storage_done:
    beqz s8, storage_rw_done
    # Only a provisioned test disk permits the destructive proof.
    lla t0, storage_guard
    addi t1, sp, 97
    li t2, 17
storage_guard_loop:
    lbu t3, 0(t0)
    lbu t4, 0(t1)
    bne t3, t4, storage_fail_stop
    addi t0, t0, 1
    addi t1, t1, 1
    addi t2, t2, -1
    bnez t2, storage_guard_loop
    # Probe persisted data before allowing a new write on this boot.
    li t0, 1
    sd t0, 64(sp)
    sd t0, 72(sp)
    mv a0, s8
    addi a1, sp, 64
    li a2, 16
    li a7, 11
    ecall
    bnez a0, storage_fail_stop
    mv a0, s8
    addi a1, sp, 80
    li a2, 81
    li a7, 12
    ecall
    li t0, 81
    bne a0, t0, storage_fail_stop
    lbu t0, 98(sp)
    li t1, 37
    li s9, 0
    beq t0, t1, storage_verify
    li t0, 2
    sd t0, 64(sp)
    li t0, 1
    sd t0, 72(sp)
    mv a0, s8
    addi a1, sp, 64
    li a2, 16
    li a7, 11
    ecall
    bnez a0, storage_fail_stop
    mv a0, s8
    addi a1, sp, 144
    li a2, 1
    li a7, 12
    ecall
    li t0, 1
    bne a0, t0, storage_fail_stop
    lbu t0, 144(sp)
    li t1, 7
    bne t0, t1, storage_fail_stop
    li t0, 1
    sd t0, 64(sp)
    li t0, 8192
    sd t0, 72(sp)
    mv a0, s8
    addi a1, sp, 64
    li a2, 16
    li a7, 11
    ecall
    bnez a0, storage_fail_stop
    mv a0, s8
    addi a1, sp, 144
    li a2, 1
    li a7, 12
    ecall
    li t0, 1
    bne a0, t0, storage_fail_stop
    lbu t0, 144(sp)
    li t1, 5
    bne t0, t1, storage_fail_stop
    li t0, 1
    sd t0, 64(sp)
    li t0, 0
    sd t0, 72(sp)
    mv a0, s8
    addi a1, sp, 64
    li a2, 3
    li a7, 11
    ecall
    bnez a0, storage_fail_stop
    mv a0, s8
    addi a1, sp, 144
    li a2, 1
    li a7, 12
    ecall
    li t0, 1
    bne a0, t0, storage_fail_stop
    lbu t0, 144(sp)
    li t1, 2
    bne t0, t1, storage_fail_stop
    li s9, 0
storage_stage:
    li t0, 4
    sd t0, 64(sp)
    sb s9, 65(sp)
    li t0, 1
    sd t0, 72(sp)
    li t0, 0
storage_fill:
    addi t1, sp, 80
    add t1, t1, t0
    slli t2, s9, 6
    add t2, t2, t0
    li t3, 37
    mul t2, t2, t3
    sb t2, 0(t1)
    addi t0, t0, 1
    li t1, 64
    blt t0, t1, storage_fill
    mv a0, s8
    addi a1, sp, 64
    li a2, 80
    li a7, 11
    ecall
    bnez a0, storage_fail_stop
    mv a0, s8
    addi a1, sp, 144
    li a2, 1
    li a7, 12
    ecall
    lbu t0, 144(sp)
    bnez t0, storage_fail_stop
    addi s9, s9, 1
    li t0, 8
    blt s9, t0, storage_stage
    li s9, 2
storage_commit_flush:
    sd s9, 64(sp)
    li t0, 1
    li t1, 2
    beq s9, t1, 91f
    li t0, 0
91: sd t0, 72(sp)
    mv a0, s8
    addi a1, sp, 64
    li a2, 16
    li a7, 11
    ecall
    bnez a0, storage_fail_stop
    mv a0, s8
    addi a1, sp, 144
    li a2, 1
    li a7, 12
    ecall
    lbu t0, 144(sp)
    bnez t0, storage_fail_stop
    addi s9, s9, 1
    li t0, 4
    blt s9, t0, storage_commit_flush
    li s9, 0
storage_verify:
    li t0, 1
    sd t0, 64(sp)
    sb s9, 65(sp)
    sd t0, 72(sp)
    mv a0, s8
    addi a1, sp, 64
    li a2, 16
    li a7, 11
    ecall
    bnez a0, storage_fail_stop
    mv a0, s8
    addi a1, sp, 80
    li a2, 81
    li a7, 12
    ecall
    li t0, 81
    bne a0, t0, storage_fail_stop
    li t0, 0
storage_compare:
    addi t1, sp, 97
    add t1, t1, t0
    lbu t1, 0(t1)
    slli t2, s9, 6
    add t2, t2, t0
    li t3, 37
    mul t2, t2, t3
    andi t2, t2, 255
    bne t1, t2, storage_fail_stop
    addi t0, t0, 1
    li t1, 64
    blt t0, t1, storage_compare
    addi s9, s9, 1
    li t0, 8
    blt s9, t0, storage_verify
    lla a0, storage_rw_ok
    lla a1, storage_rw_ok_end
    sub a1, a1, a0
    li a7, 1
    ecall
    j storage_rw_done
storage_fail_stop:
    lla a0, storage_error
    lla a1, storage_error_end
    sub a1, a1, a0
    li a7, 1
    ecall
    li a7, 2
    ecall
storage_rw_done:
    # M006 heap syscall proof: bounded pages, zero-on-allocation, shrink and reuse.
    li a0, 2
    li a7, 20
    ecall
    li t0, -1
    beq a0, t0, heap_fail
    mv s10, a0
    li t1, 0
heap_zero_loop:
    lbu t2, 0(s10)
    bnez t2, heap_fail
    addi s10, s10, 1
    addi t1, t1, 1
    li t2, 8192
    bltu t1, t2, heap_zero_loop
    li t0, 8192
    sub s10, s10, t0
    li t0, 0x5a
    sb t0, 0(s10)
    # Dirty every byte of the tail before returning it.
    li t1, 4096
    add s11, s10, t1
    mv t2, s11
heap_dirty:
    sb t0, 0(t2)
    addi t2, t2, 1
    addi t1, t1, -1
    bnez t1, heap_dirty
    li a0, 1
    li a7, 21
    ecall
    bnez a0, heap_fail
    lbu t0, 0(s10)
    li t1, 0x5a
    bne t0, t1, heap_fail
    li a0, 1
    li a7, 20
    ecall
    bne a0, s11, heap_fail
    li t1, 4096
heap_reused:
    lbu t2, 0(a0)
    bnez t2, heap_fail
    addi a0, a0, 1
    addi t1, t1, -1
    bnez t1, heap_reused
    li a0, 3
    li a7, 21
    ecall
    li t0, -1
    bne a0, t0, heap_fail
    li a0, 10
    li a7, 20
    ecall
    li t0, -1
    bne a0, t0, heap_fail
    li a0, 2
    li a7, 21
    ecall
    bnez a0, heap_fail
    lla a0, heap_ok
    lla a1, heap_ok_end
    sub a1, a1, a0
    li a7, 1
    ecall
    j heap_done
heap_fail:
    lla a0, heap_bad
    lla a1, heap_bad_end
    sub a1, a1, a0
    li a7, 1
    ecall
    li a7, 2
    ecall
heap_done:
    # Recebe do init o ID da capability concedida e usa o direito SEND.
    mv a0, s4
    mv a1, sp
    li a2, 4
    li a7, 12
    ecall
    li t0, 4
    bne a0, t0, cap_fail_1
    lw s5, 0(sp)
    mv a0, s6
    lla a1, msg_cap_use
    li a2, 3
    li a7, 11
    ecall
    bnez a0, cap_fail_2
    lla a0, msg_cap_use_ok
    lla a1, msg_cap_use_ok_end
    sub a1, a1, a0
    li a7, 1
    ecall

    # O init revoga a capability e reenvia o ID antigo. O syscall deve negá-lo.
wait_cap_revoked:
    mv a0, s4
    mv a1, sp
    li a2, 4
    li a7, 12
    ecall
    li t0, 4
    beq a0, t0, cap_revoked_message
    li a7, 3               # init ainda está processando o ACK e a revogação
    ecall
    j wait_cap_revoked
cap_revoked_message:
    lw t0, 0(sp)
    bne t0, s5, cap_fail_4
    mv a0, s5
    lla a1, msg_cap_use
    li a2, 3
    li a7, 11
    ecall
    beqz a0, cap_fail_5
    lla a0, msg_cap_revoked_ok
    lla a1, msg_cap_revoked_ok_end
    sub a1, a1, a0
    li a7, 1
    ecall

    mv a0, s2
    li a7, 13              # SYSCALL_SERVICE_RESTART deve negar o cliente
    ecall
    bnez a0, 8f
    lla a0, msg_supervisor_deny
    lla a1, msg_supervisor_deny_end
    sub a1, a1, a0
    li a7, 1
    ecall

send_ping:
    # Retry only while the supervised service endpoint is temporarily closed.
    mv a0, s0
    lla a1, msg_ping
    li a2, 4
    li a7, 11              # SYSCALL_IPC_SEND
    ecall
    beqz a0, ping_sent
    li t0, 12              # IPCError::EndpointClosed during recovery window
    beq a0, t0, wait_service
    j 5f
wait_service:
    li a7, 3               # yield until init restores the service endpoint
    ecall
    j send_ping

ping_sent:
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
8:
    lla a0, msg_supervisor_fail
    lla a1, msg_supervisor_fail_end
    sub a1, a1, a0
    li a7, 1
    ecall
    li a7, 2
    ecall
cap_fail_1:
    lla a0, msg_cap_fail_1
    lla a1, msg_cap_fail_1_end
    j cap_fail_emit
cap_fail_2:
    lla a0, msg_cap_fail_2
    lla a1, msg_cap_fail_2_end
    j cap_fail_emit
cap_fail_3:
    lla a0, msg_cap_fail_3
    lla a1, msg_cap_fail_3_end
    j cap_fail_emit
cap_fail_4:
    lla a0, msg_cap_fail_4
    lla a1, msg_cap_fail_4_end
    j cap_fail_emit
cap_fail_5:
    lla a0, msg_cap_fail_5
    lla a1, msg_cap_fail_5_end
cap_fail_emit:
    sub a1, a1, a0
    li a7, 1
    ecall
    li a7, 2
    ecall
9:
    lla a0, msg_cap_fail
    lla a1, msg_cap_fail_end
    sub a1, a1, a0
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
msg_supervisor_deny: .ascii "RDK:USER:CLI:SUPERVISOR:DENY:OK\r\n"
msg_supervisor_deny_end:
msg_supervisor_fail: .ascii "RDK:USER:CLI:SUPERVISOR:FAIL\r\n"
msg_supervisor_fail_end:
msg_cap_use: .ascii "use"
msg_cap_use_ok: .ascii "RDK:USER:CLI:CAP:USE:OK\r\n"
msg_cap_use_ok_end:
msg_cap_revoked_ok: .ascii "RDK:USER:CLI:CAP:REVOKED:OK\r\n"
msg_cap_revoked_ok_end:
msg_cap_fail: .ascii "RDK:USER:CLI:CAP:FAIL\r\n"
msg_cap_fail_end:
msg_cap_fail_1: .ascii "RDK:USER:CLI:CAP:FAIL:1\r\n"
msg_cap_fail_1_end:
msg_cap_fail_2: .ascii "RDK:USER:CLI:CAP:FAIL:2\r\n"
msg_cap_fail_2_end:
msg_cap_fail_3: .ascii "RDK:USER:CLI:CAP:FAIL:3\r\n"
msg_cap_fail_3_end:
msg_cap_fail_4: .ascii "RDK:USER:CLI:CAP:FAIL:4\r\n"
msg_cap_fail_4_end:
msg_cap_fail_5: .ascii "RDK:USER:CLI:CAP:FAIL:5\r\n"
msg_cap_fail_5_end:
storage_deny: .ascii "RDK:STORAGE:USER:DENY:OK\r\n"
storage_deny_end:
storage_read: .ascii "RDK:STORAGE:USER:READ:OK\r\n"
storage_read_end:
storage_error: .ascii "RDK:STORAGE:USER:FAIL!!!\r\n"
storage_error_end:
storage_guard: .ascii "RDK-BLOCK-TEST-v1"
storage_rw_ok: .ascii "RDK:STORAGE:USER:RW:FLUSH:OK\r\n"
storage_rw_ok_end:
heap_ok: .ascii "RDK:M006:HEAP:U:OK\r\n"
heap_ok_end:
heap_bad: .ascii "RDK:M006:HEAP:U:FAIL\r\n"
heap_bad_end:
user_cli_end:
.option pop
