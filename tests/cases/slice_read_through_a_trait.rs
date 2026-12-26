//! A trait for `&[u8]` whose default methods read and then move the slice on, as `bytes::Buf`.
pub trait Buf {
    fn remaining(&self) -> usize;
    fn chunk(&self) -> &[u8];
    fn advance(&mut self, n: usize);

    fn has_remaining(&self) -> bool {
        self.remaining() > 0
    }
    fn get_u8(&mut self) -> u8 {
        if self.remaining() < 1 {
            panic!("nothing left");
        }
        let ret = self.chunk()[0];
        self.advance(1);
        ret
    }
    fn try_get_u8(&mut self) -> Result<u8, usize> {
        if self.remaining() < 1 {
            return Err(self.remaining());
        }
        Ok(self.get_u8())
    }
    fn copy_to_slice(&mut self, mut dst: &mut [u8]) {
        while !dst.is_empty() {
            let src = self.chunk();
            let n = src.len().min(dst.len());
            dst[..n].copy_from_slice(&src[..n]);
            dst = &mut dst[n..];
            self.advance(n);
        }
    }
}

impl Buf for &[u8] {
    fn remaining(&self) -> usize {
        self.len()
    }
    fn chunk(&self) -> &[u8] {
        self
    }
    fn advance(&mut self, n: usize) {
        if self.len() < n {
            panic!("{n} asked, {} there", self.len());
        }
        *self = &self[n..];
    }
}

pub struct Owned {
    bytes: Vec<u8>,
    at: usize,
}

impl Buf for Owned {
    fn remaining(&self) -> usize {
        self.bytes.len() - self.at
    }
    fn chunk(&self) -> &[u8] {
        &self.bytes[self.at..]
    }
    fn advance(&mut self, n: usize) {
        self.at += n;
    }
}

fn main() {
    let bytes = [1u8, 2, 3, 4, 5, 6];
    let mut rest = &bytes[..];
    println!("{} {:?}", rest.get_u8(), rest);
    println!("{:?} {}", rest.try_get_u8(), rest.has_remaining());
    let mut two = [0u8; 2];
    rest.copy_to_slice(&mut two);
    println!("{two:?} {rest:?}");
    rest.advance(2);
    println!("{:?} {}", rest.try_get_u8(), rest.has_remaining());
    let mut owned = Owned { bytes: bytes.to_vec(), at: 1 };
    println!("{} {:?} {}", owned.get_u8(), owned.try_get_u8(), owned.remaining());
}
