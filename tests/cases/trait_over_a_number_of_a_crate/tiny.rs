//! Its impl for any number, as tinystr's.
use niche::Niche;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tiny<const N: usize>(pub [u8; N]);
impl<const N: usize> Niche<N> for Tiny<N> { const PATTERN: [u8; N] = [255; N]; }
