# start.S: entrada do kernel e troca de contexto (RISC-V M-mode, bare metal).
# QEMU virt (-bios none -kernel raw) entra em M-mode em 0x80000000.

.section .text.init
.global _start
.type _start, @function
_start:
    # Clear BSS before using the kernel stack or global state. This avoids
    # exposing stale RAM contents as initial kernel state on non-QEMU loaders.
    la t0, _rdk_bss_start
    la t1, _rdk_bss_end
1:
    bgeu t0, t1, 2f
    sd zero, 0(t0)
    addi t0, t0, 8
    j 1b
2:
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

    # O boot protocol RISC-V entrega o endereço do FDT em a1.
    mv a0, a1
    call rust_main

3:
    wfi
    j 3b

# ---------------------------------------------------------------------------
# trap_vector: entrada de trap em M-mode.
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
    # Kernel trap: preserve its original t0 and a0 before selecting the frame.
    la a0, _kernel_trap_frame
    sd t0,  32(a0)
    csrr t0, mscratch
    sd t0, 152(a0)
    j 2f
1:
    # User trap: mscratch holds the original a0 and a0 is the process frame.
    sd t0,  32(a0)
    csrr t0, mscratch
    sd t0, 152(a0)
2:
    # a0 = pointer to the selected TrapFrame
    sd ra,   0(a0)
    sd sp,   8(a0)
    sd gp,  16(a0)
    sd tp,  24(a0)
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
    # Save a1-a7. t0 and a0 were preserved before selecting the frame.
    sd a1, 160(a0)
    sd a2, 168(a0)
    sd a3, 176(a0)
    sd a4, 184(a0)
    sd a5, 192(a0)
    sd a6, 200(a0)
    sd a7, 208(a0)
    sd t3, 248(a0)
    sd t4, 256(a0)
    sd t5, 264(a0)
    sd t6, 272(a0)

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

    # Kernel-mode faults must use the kernel frame.
    csrw mscratch, zero

    # Chama handler Rust: trap_handler(tf_ptr) -> tf_ptr
    mv a0, s0
    call trap_handler

    # trap_handler retorna ponteiro do TrapFrame a restaurar em a0
    # (permite troca de processo no futuro)
    mv s0, a0
    j context_restore_from_s0

# ---------------------------------------------------------------------------
# context_restore: restaura TrapFrame apontado por a0 e retorna com mret.
# Usado para entrar em um processo pela primeira vez.
# ---------------------------------------------------------------------------
.global context_restore
.type context_restore, @function
context_restore:
    mv s0, a0
context_restore_from_s0:
    mv a0, s0
    # M-mode kernel frames must keep mscratch zero. U-mode frames are used by
    # the trap vector to save the next process interruption.
    ld t0, 224(a0)
    li t1, (3 << 11)
    and t0, t0, t1
    beq t0, t1, 1f
    csrw mscratch, a0
    j 2f
1:
    csrw mscratch, zero
2:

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
    ld t3, 248(a0)
    ld t4, 256(a0)
    ld t5, 264(a0)
    ld t6, 272(a0)
    ld a0, 152(a0)
    mret

# ---------------------------------------------------------------------------
# context_save: salva contexto mínimo (não usado pelo fluxo de trap atual,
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
    sd t3, 248(a0)
    sd t4, 256(a0)
    sd t5, 264(a0)
    sd t6, 272(a0)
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
    .space 280

# Símbolo externo (stack definida em main.rs)
.extern _initial_stack_space
.extern rust_main
.extern trap_handler

# Boot regression program copied into its own U-mode slot.
.section .rodata.user_isolation, "a"
.option push
.option norelax
.balign 4
.global isolation_probe_start
.global isolation_probe_end
isolation_probe_start:
    li t0, 1
    beq a1, t0, isolation_probe_store
    li t0, 2
    beq a1, t0, isolation_probe_exec
    li t0, 3
    beq a1, t0, isolation_probe_heap_free
    li t0, 4
    beq a1, t0, isolation_probe_heap_nx
    mv s0, a0                  # init region, outside this process
    li a1, 1
    li a7, 1                   # write must reject the foreign user pointer
    ecall
    li t0, -1
    bne a0, t0, 2f

    addi a0, sp, -1            # start in our region, end outside it
    li a1, 2
    li a7, 1
    ecall
    li t0, -1
    bne a0, t0, 2f

    li a0, 0
    lla a1, isolation_probe_start
    li a2, 1
    li a7, 12                  # receive rejects RX destinations before handle lookup
    ecall
    li t0, -12                 # usize::MAX - InvalidArg (11)
    bne a0, t0, 2f

    lla a0, 3f
    lla a1, 4f
    sub a1, a1, a0
    li a7, 1
    ecall
    lbu t0, 0(s0)              # PMP load-access fault, process must be contained
2:
    lla a0, 5f
    lla a1, 6f
    sub a1, a1, a0
    li a7, 1
    ecall
    li a7, 2
    ecall
3:
    .ascii "RDK:USER:PMP:SYSCALL_DENY:OK\r\n"
4:
5:
    .ascii "RDK:USER:PMP:FAIL\r\n"
6:

.balign 4
isolation_probe_store:
    lla t0, isolation_probe_start
    sb zero, 0(t0)             # RX image cannot be written in U-mode
    j 2b
isolation_probe_exec:
    addi t0, sp, -4
    sw zero, 0(t0)             # stack is writable
    jalr zero, t0, 0            # stack cannot be executed
isolation_probe_heap_free:
    li a0, 1
    li a7, 20
    ecall
    li t0, -1
    beq a0, t0, 2b
    mv s0, a0
    li a0, 1
    li a7, 21
    ecall
    bnez a0, 2b
    mv a0, s0
    li a1, 1
    li a7, 1
    ecall
    li t0, -1
    bne a0, t0, 2b
    lbu t0, 0(s0)               # released heap must fault in U-mode
    j 2b
isolation_probe_heap_nx:
    li a0, 1
    li a7, 20
    ecall
    li t0, -1
    beq a0, t0, 2b
    sw zero, 0(a0)
    jalr zero, a0, 0            # writable heap remains non-executable
isolation_probe_end:
.section .rodata.user_spin, "a"
.option push
.option norelax
.balign 4
.global user_spin_start
.global user_spin_end
user_spin_start:
1:
    addi t0, t0, 1
    j 1b
user_spin_end:
.option pop
.option pop
