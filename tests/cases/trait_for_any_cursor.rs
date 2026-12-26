//! `impl<T: AsRef<[u8]>> Buf for Cursor<T>`, as `bytes` has it: a cursor is one type in Blood whatever holds its bytes, so
//! the `T` is said by nothing.
use std::io::Cursor;

pub trait Buf {
    fn left(&self) -> usize;
    fn chunk(&self) -> &[u8];
    fn advance(&mut self, n: usize);
    fn get_u8(&mut self) -> u8 {
        let first = self.chunk()[0];
        self.advance(1);
        first
    }
    fn get_u16(&mut self) -> u16 {
        let high = self.get_u8() as u16;
        high << 8 | self.get_u8() as u16
    }
}

impl<T: AsRef<[u8]>> Buf for Cursor<T> {
    fn left(&self) -> usize {
        let all = self.get_ref().as_ref().len();
        all.saturating_sub(self.position() as usize)
    }
    fn chunk(&self) -> &[u8] {
        let all = self.get_ref().as_ref();
        &all[(self.position() as usize).min(all.len())..]
    }
    fn advance(&mut self, n: usize) {
        self.set_position(self.position() + n as u64);
    }
}

pub fn first_of<B: Buf>(buf: &mut B) -> Option<u8> {
    if buf.left() == 0 {
        return None;
    }
    Some(buf.get_u8())
}

fn main() {
    let mut owned = Cursor::new(vec![1u8, 2, 3, 4]);
    println!("{} {}", owned.get_u16(), owned.left());
    println!("{:?} {:?} {:?}", first_of(&mut owned), first_of(&mut owned), first_of(&mut owned));
    let text = b"ab";
    let mut lent = Cursor::new(&text[..]);
    println!("{} {}", lent.get_u8(), lent.left());
    println!("{:?} {:?}", first_of(&mut lent), first_of(&mut lent));
}
