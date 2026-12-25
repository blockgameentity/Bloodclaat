//! A string of a fixed capacity, under a name of its own.
pub const MAX: usize = 6;

#[derive(Clone)]
pub struct Small<const N: usize> {
    pub len: usize,
    pub bytes: [u8; N],
}

impl<const N: usize> Small<N> {
    pub fn new(s: &str) -> Small<N> {
        let mut bytes = [0u8; N];
        for (i, b) in s.bytes().take(N).enumerate() {
            bytes[i] = b;
        }
        Small { len: s.len().min(N), bytes }
    }
    pub fn text(&self) -> &str {
        std::str::from_utf8(&self.bytes[..self.len]).unwrap()
    }
}

pub type Abbreviation = Small<MAX>;
