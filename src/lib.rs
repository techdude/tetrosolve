// Stats macros and module
#[cfg(feature = "stats")]
pub mod stats;

// The macro is defined to update the counters when the stats feature is enabled,
// and to do nothing when the stats feature is disabled.
#[cfg(feature = "stats")]
macro_rules! stats_count {
    ($field:ident) => { $crate::stats::update(|s| s.$field += 1) };
}
#[cfg(not(feature = "stats"))]
macro_rules! stats_count {
    ($field:ident) => {};
}

mod polyomino;
mod grid;
mod puzzle;
mod solver;

pub use polyomino::*;
pub use grid::*;
pub use puzzle::*;
pub use solver::*;
