use std::sync::atomic::{AtomicU64, Ordering};

pub struct Ledger {
    pub entries: AtomicU64,
}

static LEDGER: Ledger = Ledger { entries: AtomicU64::new(0) };

pub fn ledger() -> &'static Ledger {
    &LEDGER
}

pub fn enter(n: u64) {
    ledger().entries.fetch_add(n, Ordering::Relaxed);
}
