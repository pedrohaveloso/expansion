//! Playing with other people. One computer hosts and decides the battle; the others fly a
//! corrected copy of it (`sim::replica`). `link` moves bytes, `wire` says what they mean,
//! and `host` and `guest` keep the battles in step.

pub mod guest;
pub mod host;
pub mod link;
pub mod wire;
