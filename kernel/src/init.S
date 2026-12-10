# init.S — Supervisor de serviços em modo usuário (M005).
# Recebe notificações IPC de falha e solicita restart pela syscall autorizada.

.section .rodata.user_init, "a"
.option push
.option norelax
.equ SERVICE_EVENT_FAULT, 1
.equ SERVICE_EVENT_RESTARTS_EXHAUSTED, 2
.balign 4
.global user_init_start
.global user_init_end
user_init_start:
    addi sp, sp, -16
    mv s0, a0                  # capability RECEIVE do endpoint de eventos
    mv s1, a1                  # PID do cliente para o selftest de delegação
    mv s2, a2                  # capability SEND|DELEGATE|REVOKE de teste
    mv s5, a3                  # RECEIVE no endpoint separado de confirmação

    lla a0, started
    lla a1, started_end
    sub a1, a1, a0
    li a7, 1                   # SYSCALL_WRITE
    ecall

    # A capability de eventos não autoriza delegação.
    mv a0, s0
    mv a1, s1
    li a2, 4                   # SEND
    li a7, 14                  # SYSCALL_CAP_DELEGATE
    ecall
    li t0, -1
    bne a0, t0, capability_fail_1

    # Não é permitido ampliar a capability fonte (ela não tem WRITE).
    mv a0, s2
    mv a1, s1
    li a2, 6                   # SEND | WRITE: escalation deve falhar
    li a7, 14
    ecall
    li t0, -1
    bne a0, t0, capability_fail_2

    # Handle fonte inexistente e PID alvo fora de u32 também são recusados.
    li a0, 0
    mv a1, s1
    li a2, 4
    li a7, 14
    ecall
    li t0, -1
    bne a0, t0, capability_fail_2
    mv a0, s2
    li a1, 0x100000001
    li a2, 4
    li a7, 14
    ecall
    li t0, -1
    bne a0, t0, capability_fail_2

    mv a0, s0
    li a7, 15                  # RECEIVE sozinho não autoriza revogar
    ecall
    li t0, -1
    bne a0, t0, capability_fail_2

    lla a0, cap_invalid_ok
    lla a1, cap_invalid_ok_end
    sub a1, a1, a0
    li a7, 1
    ecall

    mv a0, s2
    mv a1, s1
    li a2, 4                   # concede apenas SEND
    li a7, 14
    ecall
    li t0, -1
    beq a0, t0, capability_fail_3
    mv s3, a0                  # handle concedido ao cliente

    # Entrega o ID da capability ao cliente pelo endpoint de teste.
    sw s3, 0(sp)
    mv a0, s2
    mv a1, sp
    li a2, 4
    li a7, 11                  # SYSCALL_IPC_SEND
    ecall
    bnez a0, capability_fail_4

capability_wait_use:
    mv a0, s5
    mv a1, sp
    li a2, 16
    li a7, 12                  # SYSCALL_IPC_RECV
    ecall
    li t0, 3
    beq a0, t0, capability_used
    li a7, 3                   # espera cooperativamente o cliente
    ecall
    j capability_wait_use

capability_used:
    lbu t0, 0(sp)
    li t1, 0x75                # "use"
    bne t0, t1, capability_fail_5
    lbu t0, 1(sp)
    li t1, 0x73
    bne t0, t1, capability_fail_5
    lbu t0, 2(sp)
    li t1, 0x65
    bne t0, t1, capability_fail_5

    lla a0, cap_delegate_ok
    lla a1, cap_delegate_ok_end
    sub a1, a1, a0
    li a7, 1
    ecall

    # Após a revogação, devolve o ID antigo para o cliente provar que já não funciona.
    sw s3, 0(sp)
    mv a0, s2
    mv a1, sp
    li a2, 4
    li a7, 11
    ecall
    bnez a0, capability_fail_7

    mv a0, s2
    li a7, 15                  # SYSCALL_CAP_REVOKE
    ecall
    li t0, 1
    bne a0, t0, capability_fail_6
    lla a0, cap_revoke_ok
    lla a1, cap_revoke_ok_end
    sub a1, a1, a0
    li a7, 1
    ecall

    mv a0, s2
    li a7, 15
    ecall
    bnez a0, capability_fail   # revogação idempotente, sem grants restantes
    lla a0, cap_deny_ok
    lla a1, cap_deny_ok_end
    sub a1, a1, a0
    li a7, 1
    ecall

supervisor_wait:
    mv a0, s0
    mv a1, sp
    li a2, 8                   # u32 event kind + u32 service PID
    li a7, 12                  # SYSCALL_IPC_RECV
    ecall
    li t0, 8
    beq a0, t0, service_event
    li a7, 3                   # SYSCALL_YIELD quando ainda não há eventos
    ecall
    j supervisor_wait

service_event:
    lw t0, 0(sp)
    li t1, SERVICE_EVENT_FAULT
    beq t0, t1, service_fault
    li t1, SERVICE_EVENT_RESTARTS_EXHAUSTED
    beq t0, t1, service_exhausted
    j supervisor_invalid_event

service_fault:
    lw s4, 4(sp)
    li s6, 0
restart_request:
    mv a0, s4
    li a7, 13                  # SYSCALL_SERVICE_RESTART (supervisor autorizado)
    ecall
    beqz a0, supervisor_failed
    li t0, -1
    bne a0, t0, restart_complete
    bnez s6, restart_backoff_yield
    li s6, 1
    lla a0, restart_backoff
    lla a1, restart_backoff_end
    sub a1, a1, a0
    li a7, 1
    ecall
restart_backoff_yield:
    li a7, 3                   # yield enquanto o backoff monotônico não vence
    ecall
    j restart_request

restart_complete:
    lla a0, restart_ok
    lla a1, restart_ok_end
    sub a1, a1, a0
    li a7, 1
    ecall
    lla a0, supervisor_ready
    lla a1, supervisor_ready_end
    sub a1, a1, a0
    li a7, 1
    ecall
    j supervisor_wait

service_exhausted:
    lla a0, restart_exhausted
    lla a1, restart_exhausted_end
    sub a1, a1, a0
    li a7, 1
    ecall
    lla a0, supervisor_ready
    lla a1, supervisor_ready_end
    sub a1, a1, a0
    li a7, 1
    ecall
    j supervisor_wait

supervisor_invalid_event:
    lla a0, invalid_event
    lla a1, invalid_event_end
    sub a1, a1, a0
    li a7, 1
    ecall
    j supervisor_wait

supervisor_failed:
    lla a0, restart_fail
    lla a1, restart_fail_end
    sub a1, a1, a0
    li a7, 1
    ecall
    j supervisor_wait

capability_fail:
    lla a0, cap_fail
    lla a1, cap_fail_end
    sub a1, a1, a0
    li a7, 1
    ecall
    j supervisor_wait
capability_fail_1:
    lla a0, cap_fail_1
    lla a1, cap_fail_1_end
    j capability_fail_emit
capability_fail_2:
    lla a0, cap_fail_2
    lla a1, cap_fail_2_end
    j capability_fail_emit
capability_fail_3:
    lla a0, cap_fail_3
    lla a1, cap_fail_3_end
    j capability_fail_emit
capability_fail_4:
    lla a0, cap_fail_4
    lla a1, cap_fail_4_end
    j capability_fail_emit
capability_fail_5:
    lla a0, cap_fail_5
    lla a1, cap_fail_5_end
    j capability_fail_emit
capability_fail_6:
    lla a0, cap_fail_6
    lla a1, cap_fail_6_end
    j capability_fail_emit
capability_fail_7:
    lla a0, cap_fail_7
    lla a1, cap_fail_7_end
capability_fail_emit:
    sub a1, a1, a0
    li a7, 1
    ecall
    j supervisor_wait

started:
    .ascii "RDK:INIT:modo usuario OK\r\n"
started_end:
restart_ok:
    .ascii "RDK:INIT:SUPERVISED_RESTART:OK\r\n"
restart_ok_end:
supervisor_ready:
    .ascii "RDK:INIT:SUPERVISOR:READY\r\n"
supervisor_ready_end:
restart_exhausted:
    .ascii "RDK:INIT:SERVICE:RESTARTS_EXHAUSTED\r\n"
restart_exhausted_end:
invalid_event:
    .ascii "RDK:INIT:EVENT:INVALID\r\n"
invalid_event_end:
restart_fail:
    .ascii "RDK:USER:INIT:SUPERVISOR:FAIL\r\n"
restart_fail_end:
cap_delegate_ok:
    .ascii "RDK:INIT:CAP:DELEGATE:OK\r\n"
cap_delegate_ok_end:
cap_revoke_ok:
    .ascii "RDK:INIT:CAP:REVOKE:OK\r\n"
cap_revoke_ok_end:
cap_deny_ok:
    .ascii "RDK:INIT:CAP:DENY:OK\r\n"
cap_deny_ok_end:
cap_invalid_ok:
    .ascii "RDK:INIT:CAP:INVALID:DENY:OK\r\n"
cap_invalid_ok_end:
restart_backoff:
    .ascii "RDK:INIT:SERVICE:BACKOFF:WAIT\r\n"
restart_backoff_end:
cap_fail:
    .ascii "RDK:M5:CAP:FAIL\r\n"
cap_fail_end:
cap_fail_1: .ascii "RDK:M5:CAP:FAIL:1\r\n"
cap_fail_1_end:
cap_fail_2: .ascii "RDK:M5:CAP:FAIL:2\r\n"
cap_fail_2_end:
cap_fail_3: .ascii "RDK:M5:CAP:FAIL:3\r\n"
cap_fail_3_end:
cap_fail_4: .ascii "RDK:M5:CAP:FAIL:4\r\n"
cap_fail_4_end:
cap_fail_5: .ascii "RDK:M5:CAP:FAIL:5\r\n"
cap_fail_5_end:
cap_fail_6: .ascii "RDK:M5:CAP:FAIL:6\r\n"
cap_fail_6_end:
cap_fail_7: .ascii "RDK:M5:CAP:FAIL:7\r\n"
cap_fail_7_end:
user_init_end:
.option pop
