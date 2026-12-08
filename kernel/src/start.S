# start.S — Entrada do kernel e troca de contexto (RISC-V M-mode, bare metal).
# QEMU virt (-bios none -kernel raw) entra em M-mode em 0x80000000.

.section .text.init
.global _start
.type _start, @function
_start:
    # Stack inicial do kernel
    la sp, _initial_stack_space
    li t0, 32768
    add sp, sp, t0

    # Modo máquina, interrupts desabilitados durante boot
    csrw mstatus, zero

    # Vetor de traps (M-mode)
    la t0, trap_vector
    csrw mtvec, t0

    # mscratch = 0 indica trap vindo do kernel (não usado por enquanto)
    csrw mscratch, zero

    call rust_main

1:
    wfi
    j 1b

# ---------------------------------------------------------------------------
# trap_vector — entrada de trap em M-mode.
# Salva registradores no TrapFrame apontado por mscratch (se não-zero),
# senão salva em _kernel_trap_frame. Depois chama trap_handler(tf_ptr).
#
# Convenção:
#   mscratch = ponteiro para TrapFrame do processo atual (modo usuário)
#              ou 0 se trap no kernel.
# ---------------------------------------------------------------------------
.section .text
.align 4
.global trap_vector
.type trap_vector, @function
trap_vector:
    # Troca a0 com mscratch para obter ponteiro do TrapFrame
    csrrw a0, mscratch, a0
    bnez a0, 1f
    # Trap veio do kernel: usa frame kernel e restaura mscratch original
    csrrw a0, mscratch, a0      # restaura a0, mscratch volta a 0
    la a0, _kernel_trap_frame
1:
    # a0 = ponteiro para TrapFrame
    sd ra,   0(a0)
    sd sp,   8(a0)
    sd gp,  16(a0)
    sd tp,  24(a0)
    sd t0,  32(a0)
    sd t1,  40(a0)
    sd t2,  48(a0)
    sd s0,  56(a0)
    sd s1,  64(a0)
    sd s2,  72(a0)
    sd s3,  80(a0)
    sd s4,  88(a0)
    sd s5,  96(a0)
    sd s6, 104(a0)
    sd s7, 112(a0)
    sd s8, 120(a0)
    sd s9, 128(a0)
    sd s10,136(a0)
    sd s11,144(a0)
    # salva a0 original (está em mscratch) e a1-a7
    csrr t0, mscratch
    sd t0, 152(a0)   # a0 original
    sd a1, 160(a0)
    sd a2, 168(a0)
    sd a3, 176(a0)
    sd a4, 184(a0)
    sd a5, 192(a0)
    sd a6, 200(a0)
    sd a7, 208(a0)

    csrr t0, mepc
    sd t0, 216(a0)
    csrr t0, mstatus
    sd t0, 224(a0)
    csrr t0, mtval
    sd t0, 232(a0)
    csrr t0, mcause
    sd t0, 240(a0)

    # Guarda ponteiro do frame em s0 (callee-saved) e configura stack do kernel
    mv s0, a0
    la sp, _initial_stack_space
    li t0, 32768
    add sp, sp, t0

    # mscratch = ponteiro do frame atual (para próximo trap)
    csrw mscratch, s0

    # Chama handler Rust: trap_handler(tf_ptr) -> tf_ptr
    mv a0, s0
    call trap_handler

    # trap_handler retorna ponteiro do TrapFrame a restaurar em a0
    # (permite troca de processo no futuro)
    mv s0, a0
    j context_restore_from_s0

# ---------------------------------------------------------------------------
# context_restore — Restaura TrapFrame apontado por a0 e retorna com mret.
# Usado para entrar em um processo pela primeira vez.
# ---------------------------------------------------------------------------
.global context_restore
.type context_restore, @function
context_restore:
    mv s0, a0
context_restore_from_s0:
    mv a0, s0
    # configura mscratch = frame (para próximo trap vindo do usuário)
    csrw mscratch, a0

    # Restaura CSRs de M-mode
    ld t0, 216(a0)
    csrw mepc, t0
    ld t0, 224(a0)
    csrw mstatus, t0

    # Restaura registradores gerais (exceto a0 por último)
    ld ra,   0(a0)
    ld sp,   8(a0)
    ld gp,  16(a0)
    ld tp,  24(a0)
    ld t0,  32(a0)
    ld t1,  40(a0)
    ld t2,  48(a0)
    ld s0,  56(a0)
    ld s1,  64(a0)
    ld s2,  72(a0)
    ld s3,  80(a0)
    ld s4,  88(a0)
    ld s5,  96(a0)
    ld s6, 104(a0)
    ld s7, 112(a0)
    ld s8, 120(a0)
    ld s9, 128(a0)
    ld s10,136(a0)
    ld s11,144(a0)
    ld a1, 160(a0)
    ld a2, 168(a0)
    ld a3, 176(a0)
    ld a4, 184(a0)
    ld a5, 192(a0)
    ld a6, 200(a0)
    ld a7, 208(a0)
    ld a0, 152(a0)
    mret

# ---------------------------------------------------------------------------
# context_save — salva contexto mínimo (não usado pelo fluxo de trap atual,
# mantido por compatibilidade). a0 = ponteiro para TrapFrame.
# ---------------------------------------------------------------------------
.global context_save
.type context_save, @function
context_save:
    sd ra,   0(a0)
    sd sp,   8(a0)
    sd gp,  16(a0)
    sd tp,  24(a0)
    sd t0,  32(a0)
    sd t1,  40(a0)
    sd t2,  48(a0)
    sd s0,  56(a0)
    sd s1,  64(a0)
    sd s2,  72(a0)
    sd s3,  80(a0)
    sd s4,  88(a0)
    sd s5,  96(a0)
    sd s6, 104(a0)
    sd s7, 112(a0)
    sd s8, 120(a0)
    sd s9, 128(a0)
    sd s10,136(a0)
    sd s11,144(a0)
    sd a0, 152(a0)
    sd a1, 160(a0)
    sd a2, 168(a0)
    sd a3, 176(a0)
    sd a4, 184(a0)
    sd a5, 192(a0)
    sd a6, 200(a0)
    sd a7, 208(a0)
    csrr t0, mepc
    sd t0, 216(a0)
    csrr t0, mstatus
    sd t0, 224(a0)
    csrr t0, mtval
    sd t0, 232(a0)
    csrr t0, mcause
    sd t0, 240(a0)
    ret

# ---------------------------------------------------------------------------
# BSS: frame de trap para traps vindos do kernel
# ---------------------------------------------------------------------------
.section .bss
.align 3
.global _kernel_trap_frame
_kernel_trap_frame:
    .space 256

# Símbolo externo (stack definida em main.rs)
.extern _initial_stack_space
.extern rust_main
.extern trap_handler
