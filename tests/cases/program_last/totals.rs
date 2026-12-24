use std::sync::atomic::Ordering;

pub fn total() -> u64 {
    ledger::ledger().entries.load(Ordering::Relaxed)
}
