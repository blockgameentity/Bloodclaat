//! The library of a package whose program has its name, as `src/lib.rs` beside `src/main.rs`.
pub mod walk;
pub mod words;

pub static SEEN: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// How many letters `text` has, counted among all that were asked.
pub fn count(text: &str) -> u32 {
    let n = text.chars().count() as u32;
    SEEN.fetch_add(n, std::sync::atomic::Ordering::Relaxed);
    n
}
