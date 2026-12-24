// Arrays that lie in line in a struct kept at its C address: elements read and written where they
// are, the array read and written whole, and C filling it and reading what Rust wrote.
use std::sync::atomic::{AtomicU32, Ordering};
#[repr(C)]
struct Block {
    used: u32,
    name: [u8; 5],
    slots: [u64; 4],
    grid: [[u16; 2]; 3],
    last: u32,
    counts: [AtomicU32; 2],
}

unsafe extern "C" {
    fn memset(at: *mut u8, byte: i32, count: usize) -> *mut u8;
    fn memcmp(a: *const u8, b: *const u8, count: usize) -> i32;
}

fn double(values: &mut [u64]) {
    for i in 0..values.len() {
        values[i] *= 2;
    }
}

fn sum(values: &[u64]) -> u64 {
    values[0] + values[values.len() - 1]
}

fn show(block: *const Block) {
    let b = unsafe { &*block };
    let all = b.slots;
    println!("{} {:?} {all:?} {} {} {}", b.used, b.name, b.slots[2], b.grid[2][1], b.last);
}

fn main() {
    let block = Box::into_raw(Box::new(Block { used: 7, name: *b"abcde", slots: [1, 2, 3, 4], grid: [[0; 2]; 3], last: 9, counts: [AtomicU32::new(0), AtomicU32::new(5)] }));
    unsafe {
        let mut i = 0;
        while i < 4 {
            (*block).slots[i] += 10;
            i += 1;
        }
        (*block).grid[2][1] = 258;
        (*block).counts[1].fetch_add(2, Ordering::Relaxed);
        println!("{}", (*block).counts[1].load(Ordering::Relaxed));
        double(&mut (*block).slots);
        println!("{}", sum(&(*block).slots));
        *(*block).slots.as_mut_ptr().add(1) = 100;
        let t = &mut *block;
        let first = t.slots.as_mut_ptr();
        *first.add(2) = 200;
        show(block);
        (*block).slots = [8, 7, 6, 5];
        // `name` lies at offset 4, `slots` at 16.
        memset(block.cast::<u8>().add(4), b'z' as i32, 2);
        memset(block.cast::<u8>().add(16), 1, 8);
        show(block);
        let text = b"zzcde";
        println!("{}", memcmp(block.cast::<u8>().add(4), text.as_ptr(), 5));
        drop(Box::from_raw(block));
    }
}
