//! mem.rs — Gerenciamento de memória física (Marco 3: Memória e Isolamento).
//!
//! Implementa um bump allocator simples para alocação de páginas físicas.
//! Toda a memória usada pelo kernel (código, dados, BSS, stack) é reservada
//! e não é alocável.

use core::sync::atomic::{AtomicUsize, Ordering};

// ---------------------------------------------------------------------------
// Premissas da plataforma QEMU virt (documentadas no Marco 1).
// ---------------------------------------------------------------------------

/// Endereço base da DRAM no QEMU virt.
pub const DRAM_BASE: usize = 0x8000_0000;

/// Tamanho da DRAM configurado (padrão: 256 MiB via -m 256M).
pub const DRAM_SIZE: usize = 256 * 1024 * 1024;

/// Fim da DRAM.
pub const DRAM_END: usize = DRAM_BASE + DRAM_SIZE;

// ---------------------------------------------------------------------------
// Símbolos do linker (limites da imagem do kernel).
// ---------------------------------------------------------------------------

extern "C" {
    static mut _kernel_end: u8;
}

/// Endereço logo após o fim da imagem do kernel (código + dados + BSS).
fn kernel_end() -> usize {
    &raw mut _kernel_end as usize
}

// ---------------------------------------------------------------------------
// Bump allocador de páginas físicas.
// ---------------------------------------------------------------------------

/// Tamanho de uma página física.
pub const PAGE_SIZE: usize = 4096;

/// Página física alocada (endereço físico).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysPage(pub usize);

/// Ponteiro de alocação: próximo endereço físico livre.
static NEXT_PHYS_ADDR: AtomicUsize = AtomicUsize::new(0);

/// Número de páginas alocadas (para estatísticas).
static ALLOCATED_PAGES: AtomicUsize = AtomicUsize::new(0);

/// Inicializa o alocador físico de memória.
///
/// Reserva a imagem do kernel e a arena física dos processos de boot.
/// A alocação de páginas começa depois da arena de usuário.
pub fn init(user_start: usize, user_end: usize) {
    let end = kernel_end().div_ceil(PAGE_SIZE) * PAGE_SIZE;
    assert!(end <= user_start && user_start < user_end && user_end <= DRAM_END);
    NEXT_PHYS_ADDR.store(user_end, Ordering::SeqCst);
}

/// Aloca uma página física contígua.
///
/// Retorna None se não houver mais memória física disponível.
pub fn alloc_phys_page() -> Option<PhysPage> {
    let addr = reserve_page(&NEXT_PHYS_ADDR, DRAM_END)?;
    ALLOCATED_PAGES.fetch_add(1, Ordering::SeqCst);
    Some(PhysPage(addr))
}

/// Libera uma página física (no-op para bump allocator; páginas são
/// recuperadas apenas quando todo o espaço é redefinido).
pub fn _free_phys_page(_page: PhysPage) {
    // Bump allocator não suporta liberação individual.
}

/// Retorna o número de páginas físicas alocadas.
pub fn allocated_pages_count() -> usize {
    ALLOCATED_PAGES.load(Ordering::SeqCst)
}

/// Retorna o total de páginas físicas disponíveis.
pub fn total_phys_pages() -> usize {
    DRAM_SIZE / PAGE_SIZE
}

/// Endereço físico do fim da região alocada pelo bump allocator.
pub fn next_phys_addr() -> usize {
    NEXT_PHYS_ADDR.load(Ordering::SeqCst)
}

// Never publish an out-of-range cursor, even during concurrent exhaustion.
fn reserve_page(cursor: &AtomicUsize, end: usize) -> Option<usize> {
    cursor.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |addr| {
        if addr == 0 || addr % PAGE_SIZE != 0 { return None; }
        addr.checked_add(PAGE_SIZE).filter(|next| *next <= end)
    }).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exhaustion_preserves_cursor() {
        let cursor = AtomicUsize::new(PAGE_SIZE);
        assert_eq!(reserve_page(&cursor, 2 * PAGE_SIZE), Some(PAGE_SIZE));
        for _ in 0..100 {
            assert_eq!(reserve_page(&cursor, 2 * PAGE_SIZE), None);
            assert_eq!(cursor.load(Ordering::SeqCst), 2 * PAGE_SIZE);
        }
    }
    #[test]
    fn rejects_uninitialized_unaligned_and_overflow() {
        for addr in [0, PAGE_SIZE + 1, usize::MAX - (PAGE_SIZE - 1)] {
            let cursor = AtomicUsize::new(addr);
            assert_eq!(reserve_page(&cursor, usize::MAX), None);
            assert_eq!(cursor.load(Ordering::SeqCst), addr);
        }
    }
}
