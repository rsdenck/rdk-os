# init.S — Supervisor de serviços em modo usuário (M005).
# Recebe notificações IPC de falha e solicita restart pela syscall autorizada.

.section .rodata.user_init, "a"
.option push
.option norelax
.balign 4
.global user_init_start
.global user_init_end
user_init_start:
    addi sp, sp, -16
    mv s0, a0                  # capability RECEIVE do endpoint de eventos

    lla a0, started
    lla a1, started_end
    sub a1, a1, a0
    li a7, 1                   # SYSCALL_WRITE
    ecall

supervisor_wait:
    mv a0, s0
    mv a1, sp
    li a2, 4                   # u32 service PID
    li a7, 12                  # SYSCALL_IPC_RECV
    ecall
    li t0, 4
    beq a0, t0, service_fault
    li a7, 3                   # SYSCALL_YIELD quando ainda não há eventos
    ecall
    j supervisor_wait

service_fault:
    lw a0, 0(sp)
    li a7, 13                  # SYSCALL_SERVICE_RESTART (supervisor autorizado)
    ecall
    beqz a0, supervisor_failed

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

supervisor_failed:
    lla a0, restart_fail
    lla a1, restart_fail_end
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
restart_fail:
    .ascii "RDK:USER:INIT:SUPERVISOR:FAIL\r\n"
restart_fail_end:
user_init_end:
.option pop
