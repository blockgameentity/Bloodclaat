//! A trait that reads itself out of bytes for `str` and for lists of a type parameter, in a library of its own, as zerovec's `VarULE`.
use std::cmp::Ordering;

#[derive(Debug)]
pub struct Bad;

pub trait Fixed: Copy {
    fn check(bytes: &[u8]) -> Result<(), Bad>;
    fn slice_from_bytes(bytes: &[u8]) -> &[Self];
}

impl Fixed for u8 {
    fn check(bytes: &[u8]) -> Result<(), Bad> {
        if bytes.contains(&0) { Err(Bad) } else { Ok(()) }
    }
    fn slice_from_bytes(bytes: &[u8]) -> &[u8] {
        bytes
    }
}

pub trait Read {
    fn check(bytes: &[u8]) -> Result<(), Bad>;
    /// # Safety
    /// `check` has accepted the bytes.
    unsafe fn from_bytes_unchecked(bytes: &[u8]) -> &Self;
}

impl Read for str {
    fn check(bytes: &[u8]) -> Result<(), Bad> {
        std::str::from_utf8(bytes).map_err(|_| Bad)?;
        Ok(())
    }
    unsafe fn from_bytes_unchecked(bytes: &[u8]) -> &Self {
        std::str::from_utf8_unchecked(bytes)
    }
}

impl<T: Fixed> Read for [T] {
    fn check(bytes: &[u8]) -> Result<(), Bad> {
        T::check(bytes)
    }
    unsafe fn from_bytes_unchecked(bytes: &[u8]) -> &Self {
        T::slice_from_bytes(bytes)
    }
}

/// The parts of `bytes`, each behind its length.
pub struct Parts {
    bytes: Vec<u8>,
}

impl Parts {
    pub fn new(bytes: Vec<u8>) -> Self {
        Parts { bytes }
    }
    fn cut(&self, i: usize) -> Option<&[u8]> {
        let mut at = 0;
        for _ in 0..i {
            at += *self.bytes.get(at)? as usize + 1;
        }
        let n = *self.bytes.get(at)? as usize;
        self.bytes.get(at + 1..at + 1 + n)
    }
    pub fn text(&self, i: usize) -> Option<&str> {
        self.cut(i).map(|b| unsafe { <str as Read>::from_bytes_unchecked(b) })
    }
    pub fn list(&self, i: usize) -> Option<&[u8]> {
        self.cut(i).map(|b| unsafe { <[u8] as Read>::from_bytes_unchecked(b) })
    }
    pub fn order(&self, a: usize, b: usize) -> Option<Ordering> {
        Some(self.text(a)?.cmp(self.text(b)?))
    }
}
