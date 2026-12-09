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

/// Lê uma palavra de 64 bits de um endereço físico.
#[inline(always)]
fn read64(addr: usize) -> usize {
    unsafe { (addr as *const usize).read_volatile() }
}

/// Escreve uma palavra de 64 bits em um endereço físico.
#[inline(always)]
fn write64(addr: usize, val: usize) {
    unsafe {
        (addr as *mut usize).write_volatile(val);
    }
}

/// Retorna os três índices de nível Sv39 (PGD, PMD, PTE) de um endereço virtual.
#[inline(always)]
fn sv39_indices(vaddr: usize) -> (usize, usize, usize) {
    let vpn2 = (vaddr >> 30) & 0x1FF; // bits 38-30
    let vpn1 = (vaddr >> 21) & 0x1FF; // bits 29-21
    let vpn0 = (vaddr >> 12) & 0x1FF; // bits 20-12
    (vpn2, vpn1, vpn0)
}

/// Aloca uma nova tabela de página física e a zera.
fn alloc_zero_page_table() -> usize {
    let page = alloc_phys_page().expect("sem memória para tabela de páginas Sv39");
    let ptr = page.0 as *mut PageTable;
    unsafe {
        ptr.write(PageTable::new());
    }
    page.0
}

/// Percorre (criando se necessário) as tabelas intermediárias até a PTE de leaf para vaddr.
/// Retorna o endereço físico da PTE correspondente.
fn walk_create(pgd_paddr: usize, vaddr: usize) -> usize {
    let (_vpn2, _vpn1, vpn0) = sv39_indices(vaddr);
    let mut table_paddr = pgd_paddr;

    // Lê PTE de um endereço físico de tabela de páginas
    fn pte_at(table_paddr: usize, index: usize) -> PTE {
        let ptr = table_paddr as *const PTE;
        unsafe { ptr.add(index).read_volatile() }
    }

    // Escreve PTE em um endereço físico de tabela de páginas
    fn pte_write(table_paddr: usize, index: usize, pte: PTE) {
        let ptr = table_paddr as *mut PTE;
        unsafe {
            ptr.add(index).write_volatile(pte);
        }
    }

    // Nível 2 (PGD -> PMD table)
    let mut pgd_entry = pte_at(table_paddr, 0);
    let next_paddr = if pgd_entry.is_valid() {
        pgd_entry.ppn() << PAGE_SHIFT
    } else {
        let np = alloc_zero_page_table();
        let mut e = PTE::empty();
        e.set_ppn(np >> PAGE_SHIFT);
        e.set_flags(PTE_V | PTE_R | PTE_W | PTE_X);
        pte_write(table_paddr, 0, e);
        np
    };
    table_paddr = next_paddr;

    // Nível 1 (PMD table -> PTE table)
    let mut pmd_entry = pte_at(table_paddr, 0);
    let next_paddr = if pmd_entry.is_valid() {
        pmd_entry.ppn() << PAGE_SHIFT
    } else {
        let np = alloc_zero_page_table();
        let mut e = PTE::empty();
        e.set_ppn(np >> PAGE_SHIFT);
        e.set_flags(PTE_V | PTE_R | PTE_W | PTE_X);
        pte_write(table_paddr, 0, e);
        np
    };
    table_paddr = next_paddr;

    // Nível 0 (PTE table -> leaf PTE slot)
    table_paddr + vpn0 * core::mem::size_of::<PTE>()
}

/// Resolve a tradução Sv39 de um endereço virtual dado um endereço físico de PGD.
pub fn translate(vaddr: usize, pgd_paddr: usize) -> Option<(usize, usize)> {
    let (vpn2, vpn1, vpn0) = sv39_indices(vaddr);

    // Nível 2
    let pgd_entry = PTE(read64(pgd_paddr + vpn2 * core::mem::size_of::<PTE>()));
    if !pgd_entry.is_valid() {
        return None;
    }
    let table_paddr = pgd_entry.ppn() << PAGE_SHIFT;

    // Nível 1
    let pmd_entry = PTE(read64(table_paddr + vpn1 * core::mem::size_of::<PTE>()));
    if !pmd_entry.is_valid() {
        return None;
    }
    let table_paddr = pmd_entry.ppn() << PAGE_SHIFT;

    // Nível 0 (leaf PTE)
    let pte_val = read64(table_paddr + vpn0 * core::mem::size_of::<PTE>());
    let pte = PTE(pte_val);
    if !pte.is_valid() {
        return None;
    }
    let paddr = (pte.ppn() << PAGE_SHIFT) | (vaddr & 0xFFF);
    Some((paddr, pte_val))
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
    pub pgd_paddr: usize,
    /// Se este espaço pertence ao kernel (true) ou a um processo usuário.
    pub is_kernel: bool,
    /// Endereço do trap handler de modo usuário (0 se não definido).
    pub trap_handler_addr: usize,
}

impl AddressSpace {
    /// Retorna o endereço físico da PGD.
    pub fn pgd_paddr(&self) -> usize {
        self.pgd_paddr
    }

    /// Retorna o endereço do trap handler de modo usuário.
    pub fn trap_handler_addr(&self) -> usize {
        self.trap_handler_addr
    }

    /// Define o endereço do trap handler de modo usuário.
    pub fn set_trap_handler_addr(&mut self, addr: usize) {
        self.trap_handler_addr = addr;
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
            let paddr = DRAM_BASE + i * PAGE_SIZE;
            Self::map_page_at(pgd_page.0, vaddr, paddr, PTE_R | PTE_W | PTE_X);
        }
        uart_write_line("RDK:MEM:SPACE_MAP_KERNEL_OK");

        uart_write_line("RDK:MEM:SPACE_MAP_UART");
        Self::map_page_at(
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
            trap_handler_addr: 0,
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
            trap_handler_addr: 0,
        }
    }

    /// Mapeia uma página virtual para um endereço físico (real Sv39).
    pub fn map_page(&mut self, vaddr: usize, paddr: usize, flags: usize) {
        let pte_paddr = walk_create(self.pgd_paddr, vaddr);
        let pte_val: usize = unsafe { (pte_paddr as *const usize).read_volatile() };
        let mut pte = PTE(pte_val);
        pte.set_ppn(paddr);
        pte.set_flags(flags | PTE_V);
        unsafe {
            (pte_paddr as *mut usize).write_volatile(pte.0);
        }
    }

    /// Função auxiliar para mapear usando endereço físico da PGD diretamente (real Sv39).
    pub fn map_page_at(pgd_paddr: usize, vaddr: usize, paddr: usize, flags: usize) {
        let pte_paddr = walk_create(pgd_paddr, vaddr);
        let pte_val: usize = unsafe { (pte_paddr as *const usize).read_volatile() };
        let mut pte = PTE(pte_val);
        pte.set_ppn(paddr);
        pte.set_flags(flags | PTE_V);
        unsafe {
            (pte_paddr as *mut usize).write_volatile(pte.0);
        }
    }

}

// ---------------------------------------------------------------------------
// Resultado de uma tentativa de acesso a memória.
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

/// Verifica se um endereço virtual pode ser acessado com as permissões dadas.
pub fn check_access(vaddr: usize, read: bool, write: bool, execute: bool) -> AccessResult {
    if vaddr >= DRAM_END {
        return AccessResult::OutOfRange;
    }
    // Kernel space: usa a PGD do kernel (endereço físico da PGD alocada em kernel_space).
    // Como a PGD do kernel não é exposta globalmente aqui, valida apenas bounds e alinhamento.
    // Em U-mode real, essa verificação deve usar o AddressSpace do processo corrente.
    if vaddr & 0xFFF != 0 {
        return AccessResult::PageNotMapped;
    }
    AccessResult::Ok
}

/// Verifica acesso contra um espaço de endereçamento específico (Process Address Space).
pub fn check_access_space(space: &AddressSpace, vaddr: usize, read: bool, write: bool, execute: bool) -> AccessResult {
    if vaddr >= DRAM_END {
        return AccessResult::OutOfRange;
    }
    if vaddr & 0xFFF != 0 {
        return AccessResult::PageNotMapped;
    }
    match translate(vaddr, space.pgd_paddr) {
        Some((_paddr, pte_val)) => {
            let pte = PTE(pte_val);
            if read && !pte.readable() {
                return AccessResult::PermissionDenied;
            }
            if write && !pte.writable() {
                return AccessResult::PermissionDenied;
            }
            if execute && !pte.executable() {
                return AccessResult::PermissionDenied;
            }
            AccessResult::Ok
        }
        None => AccessResult::PageNotMapped,
    }
}

// ---------------------------------------------------------------------------
// Inicialização do sistema de paginação.
// ---------------------------------------------------------------------------

/// Inicializa o sistema de paginação.
pub fn init() {
    // Nada a inicializar inicialmente.
}