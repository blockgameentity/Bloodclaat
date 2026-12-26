// A trait with provided methods for `io::Cursor<T>` of any `T: AsRef<[u8]>`, as bytes' `Buf`: the cursor
// of the runtime holds bytes, whatever `T` was, so nothing it is written as names `T`.
use std::io::Cursor;

pub trait Buf {
    fn remaining(&self) -> usize;
    fn chunk(&self) -> &[u8];
    fn advance(&mut self, cnt: usize);

    fn has_remaining(&self) -> bool {
        self.remaining() > 0
    }

    fn try_copy_to_slice(&mut self, dst: &mut [u8]) -> Result<(), usize> {
        if self.remaining() < dst.len() {
            return Err(self.remaining());
        }
        let n = dst.len();
        dst.copy_from_slice(&self.chunk()[..n]);
        self.advance(n);
        Ok(())
    }

    fn copy_to_slice(&mut self, dst: &mut [u8]) {
        self.try_copy_to_slice(dst).unwrap_or_else(|left| panic!("only {left} left"));
    }

    fn get_uint(&mut self, nbytes: usize) -> u64 {
        let mut buf = [0u8; 8];
        self.copy_to_slice(&mut buf[8 - nbytes..]);
        u64::from_be_bytes(buf)
    }

    fn get_int(&mut self, nbytes: usize) -> i64 {
        let shift = 64 - nbytes * 8;
        ((self.get_uint(nbytes) << shift) as i64) >> shift
    }

    fn try_get_u16(&mut self) -> Result<u16, usize> {
        let mut buf = [0u8; 2];
        self.try_copy_to_slice(&mut buf)?;
        Ok(u16::from_be_bytes(buf))
    }
}

impl<T: AsRef<[u8]>> Buf for Cursor<T> {
    fn remaining(&self) -> usize {
        self.get_ref().as_ref().len().saturating_sub(self.position() as usize)
    }
    fn chunk(&self) -> &[u8] {
        let slice = self.get_ref().as_ref();
        let pos = slice.len().min(self.position() as usize);
        &slice[pos..]
    }
    fn advance(&mut self, cnt: usize) {
        let pos = self.position() + cnt as u64;
        self.set_position(pos);
    }
}

fn rest<B: Buf>(mut b: B) -> Vec<u64> {
    let mut all = Vec::new();
    while b.has_remaining() {
        all.push(b.get_uint(1));
    }
    all
}

fn main() {
    let mut owned = Cursor::new(vec![1u8, 2, 255, 254, 5, 6, 7]);
    println!("{} {} {}", owned.get_uint(2), owned.get_int(2), owned.position());
    println!("{:?} {:?} {:?}", owned.try_get_u16(), owned.try_get_u16(), owned.chunk());
    let text = String::from("abcd");
    let mut lent = Cursor::new(text.as_bytes());
    println!("{} {:?}", lent.has_remaining(), lent.try_get_u16());
    println!("{} {}", lent.remaining(), lent.get_int(1));
    println!("{:?}", rest(Cursor::new(vec![9u8, 8])));
    println!("{:?}", rest(lent));
}
