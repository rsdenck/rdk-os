# init.S — Primeiro processo em modo usuário (Marco 5).
#
# Este programa roda em modo usuário e faz syscalls via ecall.
# Ele é carregado pelo kernel e executado após context_restore.
#
# Syscalls:
#   SYSCALL_WRITE (1): a0=ptr, a1=len -> escreve na UART
#   SYSCALL_EXIT (2):  -> encerra o processo
#   SYSCALL_YIELD (3): -> cede a CPU

.section .rodata.user_init, "a"
.option push
.option norelax
.balign 4
.global user_init_start
.global user_init_end
user_init_start:
    # Syscall WRITE: a7=1, a0=msg, a1=msg_len
    lla a0, msg
    lla a1, user_init_end
    sub a1, a1, a0
    li a7, 1          # SYSCALL_WRITE
    ecall

    # Syscall EXIT: a7=2
    li a7, 2          # SYSCALL_EXIT
    ecall

msg:
    .ascii "RDK:INIT:modo usuario OK\r\n"
user_init_end:
.option pop
