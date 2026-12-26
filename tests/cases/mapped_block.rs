// A block of memory that a type derefs to as a slice, as a mapping is: read, written and addressed in place.
use std::ops::{Deref, DerefMut};
use std::slice;

struct Inner { ptr: *mut u8, len: usize }
impl Inner {
    fn ptr(&self) -> *const u8 { self.ptr as *const u8 }
    fn mut_ptr(&mut self) -> *mut u8 { self.ptr }
    fn len(&self) -> usize { self.len }
}
struct Block { inner: Inner }
impl Block {
    fn new(len: usize) -> Result<Block, String> {
        if len == 0 { return Err("empty".to_string()); }
        let ptr = unsafe { std::alloc::alloc_zeroed(std::alloc::Layout::from_size_align(len, 16).unwrap()) };
        Ok(Block { inner: Inner { ptr, len } })
    }
}
impl Drop for Block { fn drop(&mut self) { unsafe { std::alloc::dealloc(self.inner.ptr, std::alloc::Layout::from_size_align(self.inner.len, 16).unwrap()) } println!("freed"); } }
impl Deref for Block { type Target = [u8]; fn deref(&self) -> &[u8] { unsafe { slice::from_raw_parts(self.inner.ptr(), self.inner.len()) } } }
impl DerefMut for Block { fn deref_mut(&mut self) -> &mut [u8] { unsafe { slice::from_raw_parts_mut(self.inner.mut_ptr(), self.inner.len()) } } }

struct Stubs { memory: Block, used: usize }
impl Stubs {
    fn emit(&mut self, value: u64) -> Result<usize, String> {
        if self.used + 16 > self.memory.len() { return Err("full".to_string()); }
        let mut code = [0xCCu8; 16];
        code[2..10].copy_from_slice(&value.to_le_bytes());
        self.memory[self.used..self.used + 16].copy_from_slice(&code);
        let at = self.memory.as_ptr() as usize + self.used;
        self.used += 16;
        Ok(at)
    }
}
fn fill(to: &mut [u8], with: u8) { for b in to.iter_mut() { *b = with; } }
fn sum(of: &[u8]) -> u32 { of.iter().map(|b| *b as u32).sum() }

fn main() {
    let mut block = match Block::new(64) { Ok(b) => b, Err(e) => { println!("{e}"); return; } };
    let start = block.as_ptr() as usize;
    let mut used = 0;
    for part in [[1u8, 2, 3], [4, 5, 6]] {
        block[used..used + part.len()].copy_from_slice(&part);
        used = (used + part.len()).next_multiple_of(16);
    }
    block[40] = 9;
    block[41] += 3;
    println!("{:?} {} {} {}", &block[14..20], block[40], block[41], sum(&block));
    println!("{}", unsafe { *((start + 17) as *const u8) });
    fill(&mut block[60..], 7);
    println!("{} {}", sum(&block), block.len());
    block.fill(1);
    println!("{} {}", sum(&block), block.as_mut_ptr() as usize == start);
    let mut stubs = Stubs { memory: block, used: 32 };
    let at = stubs.emit(0x1122334455667788).unwrap();
    println!("{} {:x}", at - start, unsafe { ((at + 2) as *const u64).read_unaligned() });
    println!("{:?} {:?}", stubs.emit(5).map(|a| a - start), stubs.emit(6).map(|a| a - start));
    println!("{:?}", Block::new(0).err());
}
