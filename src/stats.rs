use std::cell::Cell;

// This module is used to track solver statistics.
// It's only enabled when the stats feature is enabled.

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SolveStats {
    pub can_place_piece_count: u64,
    pub grid_copy_count: u64,
}

thread_local! {
    static STATS: Cell<SolveStats> = Cell::new(SolveStats::default());
}

pub fn reset() {
    STATS.with(|s| s.set(SolveStats::default()));
}
pub fn snapshot() -> SolveStats {
    STATS.with(|s| s.get())
}

#[doc(hidden)]
pub fn update(f: impl FnOnce(&mut SolveStats)) {
    let mut s = STATS.get();
    f(&mut s);
    STATS.set(s);
}
