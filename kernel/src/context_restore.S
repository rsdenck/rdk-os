.section .text
.globl context_restore
.type context_restore, @function

context_restore:
    # a0 = ponteiro para TrapFrame
    ld t0, 216(a0)    # carregar sepc do TrapFrame
    csrw sepc, t0     # restaurar sepc
    li t0, 0x880      # mstatus: MPIE=1 (bit 7), MPP=1 (bits 11-12 = modo usuário)
    csrw mstatus, t0  # configurar mstatus
    mret              # retornar para modo usuário em sepc