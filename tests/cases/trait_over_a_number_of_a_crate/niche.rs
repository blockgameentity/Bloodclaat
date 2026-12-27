//! The trait, as zerovec's.
pub trait Niche<const N: usize> { const PATTERN: [u8; N]; }
