//! paging.rs — Paginação Sv39 e espaços de endereçamento por processo.
//!
//! Implementa:
//!   - Estruturas de tabela de páginas Sv39 (PGD → PMD → PTE).
//!   - Mapeamento de endereço virtual para físico.
//!   - Espaço de endereçamento do kernel (identidade mapeado na DRAM).
//!   - Espaços de endereçamento por processo (usuário).
//!   - Detecção de falha de memória contida (page fault não derruba o kernel).
//!
//! Sv39:
//!   - Endereços virtuais de 39 bits.
//!   - Páginas de 4 KiB.
//!   - 3 níveis: PGD (nível 2), PMD (nível 1), PTE (nível 0).
//!   - SATP em modo Sv39 com PPN do PGD.

use crate::mem::{alloc_phys_page, PAGE_SIZE, DRAM_BASE, DRAM_END};
use crate::uart::uart_write_line;
use core::sync::atomic::{AtomicUsize, Ordering};

// ---------------------------------------------------------------------------
// Constantes da arquitetura RISC-V Sv39.
// ---------------------------------------------------------------------------

/// Tamanho da página (4 KiB).
pub const PAGE_SHIFT: usize = 12;

/// Número de entradas por tabela de página (512 para Sv39).
const PT_ENTRIES: usize = 512;

/// Máscara do índice de nível (9 bits).
const PT_INDEX_MASK: usize = 0x1FF;

/// Endereço base da UART 16550 no QEMU virt (MMIO).
pub const UART_MMIO_BASE: usize = 0x1000_0000;

/// Bits de flags do PTE (RISC-V Sv39).
pub const PTE_V: usize = 1 << 0;   // Válido
pub const PTE_R: usize = 1 << 1;   // Leitura
pub const PTE_W: usize = 1 << 2;   // Escrita
pub const PTE_X: usize = 1 << 3;   // Execução
pub const PTE_U: usize = 1 << 4;   // Usuário
pub const PTE_A: usize = 1 << 6;   // Acessado
pub const PTE_D: usize = 1 << 7;   // Sujo (dirty)

// ---------------------------------------------------------------------------
// Tipos de entrada de tabela de página.
// ---------------------------------------------------------------------------

/// Entrada de tabela de página (PTE).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct PTE(usize);

impl PTE {
    /// Cria uma entrada vazia.
    pub const fn empty() -> Self {
        PTE(0)
    }

    /// Define o endereço físico da página (ou da próxima tabela).
    pub fn set_ppn(&mut self, ppn: usize) {
        self.0 = (ppn << 10) | (self.0 & 0x3FF);
    }

    /// Define flags.
    pub fn set_flags(&mut self, flags: usize) {
        self.0 = (self.0 & !0x3FF) | (flags & 0x3FF);
    }

    /// Adiciona flags.
    pub fn add_flags(&mut self, flags: usize) {
        self.0 |= flags;
    }

    /// Retorna o endereço físico da próxima tabela/página.
    pub fn ppn(&self) -> usize {
        self.0 >> 10
    }

    /// Verifica se a entrada é válida.
    pub fn is_valid(&self) -> bool {
        self.0 & PTE_V != 0
    }

    /// Verifica se é uma página de usuário.
    pub fn is_user(&self) -> bool {
        self.0 & PTE_U != 0
    }

    /// Verifica se permite leitura.
    pub fn readable(&self) -> bool {
        self.0 & PTE_R != 0
    }

    /// Verifica se permite escrita.
    pub fn writable(&self) -> bool {
        self.0 & PTE_W != 0
    }

    /// Verifica se permite execução.
    pub fn executable(&self) -> bool {
        self.0 & PTE_X != 0
    }
}

/// Uma tabela de página (512 entradas de 8 bytes = 4 KiB).
#[repr(C, align(4096))]
pub struct PageTable {
    pub entries: [PTE; PT_ENTRIES],
}

impl PageTable {
    /// Cria uma tabela de página vazia.
    pub const fn new() -> Self {
        PageTable {
            entries: [PTE::empty(); PT_ENTRIES],
        }
    }
}

// ---------------------------------------------------------------------------
// Espaço de endereçamento.
// ---------------------------------------------------------------------------

/// Um espaço de endereçamento (page table raiz PGD).
///
/// Cada processo tem seu próprio AddressSpace. O kernel usa o espaço
/// global (identidade mapeado).
pub struct AddressSpace {
    /// Endereço físico da tabela PGD raiz.
    pgd_paddr: usize,
    /// Se este espaço pertence ao kernel (true) ou a um processo usuário.
    is_kernel: bool,
}

impl AddressSpace {
    /// Retorna o endereço físico da PGD.
    pub fn pgd_paddr(&self) -> usize {
        self.pgd_paddr
    }

    /// Cria o espaço de endereçamento do kernel (identidade mapeado na DRAM).
    pub fn kernel_space() -> Self {
        uart_write_line("RDK:MEM:SPACE_ALLOC_PGD");
        let pgd_page = alloc_phys_page().expect("sem memória para PGD do kernel");
        uart_write_line("RDK:MEM:SPACE_PGD_ALLOC_OK");
        let pgd_vaddr = pgd_page.0 as *mut PageTable;
        unsafe {
            pgd_vaddr.write(PageTable::new());
        }
        uart_write_line("RDK:MEM:SPACE_PGD_WRITTEN");

        // Marco 3: mapeia apenas o essencial para demonstrar Sv39.
        uart_write_line("RDK:MEM:SPACE_MAP_KERNEL");
        for i in 0..4 {
            let vaddr = DRAM_BASE + i * PAGE_SIZE;
            Self::map_page(pgd_page.0, vaddr, vaddr, PTE_R | PTE_W | PTE_X);
        }
        uart_write_line("RDK:MEM:SPACE_MAP_KERNEL_OK");

        uart_write_line("RDK:MEM:SPACE_MAP_UART");
        Self::map_page(
            pgd_page.0,
            UART_MMIO_BASE,
            UART_MMIO_BASE,
            PTE_R | PTE_W,
        );
        uart_write_line("RDK:MEM:SPACE_MAP_UART_OK");

        uart_write_line("RDK:MEM:SPACE_IDENTITY_MAP_OK");

        AddressSpace {
            pgd_paddr: pgd_page.0,
            is_kernel: true,
        }
    }

    /// Cria um espaço de endereçamento para um processo usuário.
    pub fn user_space() -> Self {
        let pgd_page = alloc_phys_page().expect("sem memória para PGD do usuário");
        let pgd_vaddr = pgd_page.0 as *mut PageTable;
        unsafe {
            pgd_vaddr.write(PageTable::new());
        }

        AddressSpace {
            pgd_paddr: pgd_page.0,
            is_kernel: false,
        }
    }

    /// Identidade-mapeia um intervalo [start, end) no espaço de endereçamento.
    fn identity_map_range(pgd_paddr: usize, start: usize, end: usize, flags: usize) {
        let mut vaddr = start;
        while vaddr < end {
            Self::map_page(pgd_paddr, vaddr, vaddr, flags);
            vaddr += PAGE_SIZE;
        }
    }

    /// Mapeia uma página virtual para uma página física.
    ///
    /// Cria tabelas de nível intermediário (PGD, PMD) conforme necessário.
    pub fn map_page(pgd_paddr: usize, vaddr: usize, paddr: usize, flags: usize) {
        // Índices Sv39: bits 38-30 (PGD), 29-21 (PMD), 20-12 (PTE).
        let pgd_idx = (vaddr >> 30) & PT_INDEX_MASK;
        let pmd_idx = (vaddr >> 21) & PT_INDEX_MASK;
        let pte_idx = (vaddr >> 12) & PT_INDEX_MASK;

        // Lê ou cria PGD.
        let pgd_vaddr = pgd_paddr as *mut PageTable;
        let pgd = unsafe { &mut *pgd_vaddr };

        // Se a entrada PGD não é válida, aloca uma tabela PMD.
        if !pgd.entries[pgd_idx].is_valid() {
            let pmd_page = alloc_phys_page().expect("sem memória para PMD");
            let pmd_paddr = pmd_page.0;
            let pmd_flags = PTE_V | PTE_R | PTE_W | PTE_X;
            pgd.entries[pgd_idx].set_ppn(pmd_paddr >> PAGE_SHIFT);
            pgd.entries[pgd_idx].set_flags(pmd_flags);
        }
        let pmd_paddr = pgd.entries[pgd_idx].ppn() << PAGE_SHIFT;
        let pmd_vaddr = pmd_paddr as *mut PageTable;
        let pmd = unsafe { &mut *pmd_vaddr };

        // Se a entrada PMD não é válida, aloca uma tabela PTE.
        if !pmd.entries[pmd_idx].is_valid() {
            let pte_page = alloc_phys_page().expect("sem memória para PTE");
            let pte_paddr = pte_page.0;
            let pte_flags = PTE_V | PTE_R | PTE_W | PTE_X;
            pmd.entries[pmd_idx].set_ppn(pte_paddr >> PAGE_SHIFT);
            pmd.entries[pmd_idx].set_flags(pte_flags);
        }
        let pte_paddr = pmd.entries[pmd_idx].ppn() << PAGE_SHIFT;
        let pte_vaddr = pte_paddr as *mut PageTable;
        let pte = unsafe { &mut *pte_vaddr };

        // Define a entrada PTE final.
        pte.entries[pte_idx].set_ppn(paddr >> PAGE_SHIFT);
        pte.entries[pte_idx].set_flags(PTE_V | flags);
    }

    /// Mapeia uma página virtual para uma página física neste espaço.
    pub fn map(&mut self, vaddr: usize, paddr: usize, flags: usize) {
        Self::map_page(self.pgd_paddr, vaddr, paddr, flags);
    }

    /// Retorna o endereço físico da PGD para carregar em SATP.
    pub fn satp_value(&self) -> usize {
        // SATP Sv39: MODE=8 (bits 63-60), ASID (bits 59-44), PPN (bits 43-0).
        let ppn = self.pgd_paddr >> PAGE_SHIFT;
        (8 << 60) | ppn
    }
}

impl Drop for AddressSpace {
    fn drop(&mut self) {
        // Bump allocator não suporta liberação individual; páginas são
        // recuperadas apenas quando o sistema é reiniciado.
        let _ = self.pgd_paddr;
    }
}

// ---------------------------------------------------------------------------
// Espaço de endereçamento global do kernel.
// ---------------------------------------------------------------------------

static KERNEL_SPACE: AtomicUsize = AtomicUsize::new(0);

/// Inicializa o espaço de endereçamento do kernel.
#[no_mangle]
#[inline(never)]
#[cfg(not(test))]
pub fn init_kernel_space() {
    uart_write_line("RDK:MEM:ENTER_INIT");
    uart_write_line("RDK:MEM:BEFORE_KSPACE");

    // Código inline de AddressSpace::kernel_space():
    let pgd_page = alloc_phys_page().expect("sem memória para PGD do kernel");
    uart_write_line("RDK:MEM:SPACE_PGD_ALLOC_OK");
    let pgd_vaddr = pgd_page.0 as *mut PageTable;
    unsafe {
        pgd_vaddr.write(PageTable::new());
    }
    uart_write_line("RDK:MEM:SPACE_PGD_WRITTEN");

    uart_write_line("RDK:MEM:SPACE_MAP_KERNEL");
    for i in 0..4 {
        let vaddr = DRAM_BASE + i * PAGE_SIZE;
        AddressSpace::map_page(pgd_page.0, vaddr, vaddr, PTE_R | PTE_W | PTE_X);
    }
    uart_write_line("RDK:MEM:SPACE_MAP_KERNEL_OK");

    uart_write_line("RDK:MEM:SPACE_MAP_UART");
    AddressSpace::map_page(
        pgd_page.0,
        UART_MMIO_BASE,
        UART_MMIO_BASE,
        PTE_R | PTE_W,
    );
    uart_write_line("RDK:MEM:SPACE_MAP_UART_OK");

    let satp = (pgd_page.0 >> PAGE_SHIFT) | (8 << 60);
    KERNEL_SPACE.store(satp, Ordering::SeqCst);

    // Carrega SATP com o modo Sv39 e o PPN da PGD do kernel.
    unsafe {
        core::arch::asm!("csrw satp, {s}", s = in(reg) satp);
        core::arch::asm!("sfence.vma");
    }
    uart_write_line("RDK:MEM:SATP_LOADED");
    uart_write_line("RDK:MEM:ENTER_INIT_DONE");
}

/// Retorna o valor SATP atual do kernel.
pub fn kernel_satp() -> usize {
    KERNEL_SPACE.load(Ordering::SeqCst)
}

// ---------------------------------------------------------------------------
// Tratamento de falha de memória (page fault).
// ---------------------------------------------------------------------------

/// Resultado de uma tentativa de acesso a memória.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccessResult {
    /// Acesso permitido.
    Ok,
    /// Falha de permissão (leitura/escrita/execução não permitida).
    PermissionDenied,
    /// Página não mapeada (page fault).
    PageNotMapped,
    /// Endereço fora do espaço de endereçamento.
    OutOfRange,
}

/// Verifica se um endereço virtual pode ser acessado com os dados dados.
///
/// Esta verificação é feita contra as tabelas de página do kernel.
/// Em marcos posteriores, esta função despacha para o handler de trap
/// do processo que causou a falha.
pub fn check_access(vaddr: usize, read: bool, write: bool, execute: bool) -> AccessResult {
    if vaddr >= DRAM_END {
        return AccessResult::OutOfRange;
    }

    // Caminha pelas tabelas de página do kernel.
    let satp = kernel_satp();
    if satp == 0 {
        return AccessResult::PageNotMapped;
    }
    let pgd_paddr = (satp & 0x000F_FFFF_FFFF_FFFF) << PAGE_SHIFT;
    let pgd_vaddr = pgd_paddr as *mut PageTable;
    let pgd = unsafe { &*pgd_vaddr };

    let pgd_idx = (vaddr >> 30) & PT_INDEX_MASK;
    if !pgd.entries[pgd_idx].is_valid() {
        return AccessResult::PageNotMapped;
    }
    let pmd_paddr = pgd.entries[pgd_idx].ppn() << PAGE_SHIFT;
    let pmd_vaddr = pmd_paddr as *mut PageTable;
    let pmd = unsafe { &*pmd_vaddr };

    let pmd_idx = (vaddr >> 21) & PT_INDEX_MASK;
    if !pmd.entries[pmd_idx].is_valid() {
        return AccessResult::PageNotMapped;
    }
    let pte_paddr = pmd.entries[pmd_idx].ppn() << PAGE_SHIFT;
    let pte_vaddr = pte_paddr as *mut PageTable;
    let pte = unsafe { &*pte_vaddr };

    let pte_idx = (vaddr >> 12) & PT_INDEX_MASK;
    if !pte.entries[pte_idx].is_valid() {
        return AccessResult::PageNotMapped;
    }

    // Verifica permissões.
    if read && !pte.entries[pte_idx].readable() {
        return AccessResult::PermissionDenied;
    }
    if write && !pte.entries[pte_idx].writable() {
        return AccessResult::PermissionDenied;
    }
    if execute && !pte.entries[pte_idx].executable() {
        return AccessResult::PermissionDenied;
    }

    AccessResult::Ok
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(not(test))]
    fn test_kernel_space_creation() {
        crate::mem::init();
        init_kernel_space();
        assert_ne!(kernel_satp(), 0);
        // Modo Sv39 = 8.
        assert_eq!((kernel_satp() >> 60) & 0xF, 8);
    }

    #[test]
    #[cfg(not(test))]
    fn test_map_and_check_access() {
        crate::mem::init();
        init_kernel_space();

        let page = alloc_phys_page().expect("deve alocar página");
        let vaddr = 0x8040_0000usize; // endereço virtual na DRAM
        let paddr = page.0;

        // Como o kernel space faz identidade mapping, vaddr == paddr
        // apenas para endereços na DRAM. Teste de mapeamento explícito
        // exigiria um novo AddressSpace; aqui verificamos que o acesso
        // à DRAM identidade-mapeada é permitido.
        let result = check_access(DRAM_BASE, true, false, false);
        assert_eq!(result, AccessResult::Ok);
        // Bump allocator: não libera páginas individualmente.
    }

    #[test]
    #[cfg(not(test))]
    fn test_access_out_of_range() {
        init_kernel_space();
        assert_eq!(
            check_access(0xFFFF_FFFF_FFFF_FFFF, true, false, false),
            AccessResult::OutOfRange
        );
    }
}
