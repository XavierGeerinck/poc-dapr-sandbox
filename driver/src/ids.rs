//! IDs that are not reused after the driver restarts.
//!
//! daprd may keep a VM or session ID across a driver restart, and a counter
//! that starts again would then make that ID name something else. So every
//! ID also carries a random part, drawn anew by each pool and each backend.

use std::sync::atomic::{AtomicU64, Ordering};

/// 64 random bits from the OS, as 16 hex digits. Panics if the OS has no
/// randomness to give: a predictable value could repeat an earlier ID.
pub fn random_part() -> String {
    let mut bytes = [0u8; 8];
    getrandom::fill(&mut bytes).expect("reading the OS random source");
    format!("{:016x}", u64::from_ne_bytes(bytes))
}

/// Hands out a backend's session IDs: `s<random part>-<1, 2, ...>`.
pub struct SessionIds {
    random: String,
    last: AtomicU64,
}

impl Default for SessionIds {
    fn default() -> Self {
        SessionIds {
            random: random_part(),
            last: AtomicU64::new(0),
        }
    }
}

impl SessionIds {
    pub fn next_id(&self) -> String {
        let n = self.last.fetch_add(1, Ordering::Relaxed) + 1;
        format!("s{}-{n}", self.random)
    }
}
