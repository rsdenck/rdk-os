//! Bounded network polling budget for a continuously pending work burst.

pub const BURST_LIMIT: u32 = 2048;
pub const COOLDOWN_TICKS: u32 = 20;

#[derive(Clone, Copy)]
pub struct Budget {
    fast_ticks: u32,
    cooldown_ticks: u32,
}

impl Budget {
    pub const fn new() -> Self {
        Self {
            fast_ticks: 0,
            cooldown_ticks: 0,
        }
    }

    /// IRQ arrival does not extend a burst. Pending work receives short fast
    /// bursts separated by a fixed number of normal timer intervals.
    pub fn next(&mut self, pending: bool) -> bool {
        if !pending {
            self.fast_ticks = 0;
            self.cooldown_ticks = 0;
            return false;
        }
        if self.cooldown_ticks > 0 {
            self.cooldown_ticks -= 1;
            return false;
        }
        if self.fast_ticks < BURST_LIMIT {
            self.fast_ticks += 1;
            return true;
        }
        self.fast_ticks = 0;
        self.cooldown_ticks = COOLDOWN_TICKS - 1;
        false
    }
}

#[cfg(test)]
mod tests {
    use super::{Budget, BURST_LIMIT, COOLDOWN_TICKS};

    #[test]
    fn pending_burst_is_bounded_and_recovers_after_drain() {
        let mut budget = Budget::new();
        assert!(budget.next(true));
        for _ in 1..BURST_LIMIT {
            assert!(budget.next(true));
        }
        assert!(!budget.next(true));
        for _ in 1..COOLDOWN_TICKS {
            assert!(!budget.next(true));
        }
        assert!(budget.next(true));
        assert!(!budget.next(false));
        assert!(budget.next(true));
    }
}
