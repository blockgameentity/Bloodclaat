use std::alloc::{alloc_zeroed, Layout};

struct Buffer {
    base: *mut u8,
    size: usize,
}

impl Buffer {
    unsafe fn bytes_mut(&self, at: usize, len: usize) -> Option<&mut [u8]> {
        if at + len > self.size {
            return None;
        }
        Some(unsafe { std::slice::from_raw_parts_mut(self.base.add(at), len) })
    }
}

fn direct(b: &Buffer) -> Option<Vec<u8>> {
    unsafe { b.bytes_mut(1, 3) }.map(|s| s.to_vec())
}

fn told(b: &Buffer, n: usize) -> Result<Vec<u8>, String> {
    unsafe { b.bytes_mut(1, n) }.map(|s| s.to_vec()).ok_or_else(|| "not mapped".to_string())
}

fn each(b: &Buffer, sizes: &[usize]) -> Vec<Option<Vec<u8>>> {
    sizes.iter().map(|&n| unsafe { b.bytes_mut(1, n) }.map(|s| s.to_vec())).collect()
}

fn each_told(b: &Buffer, sizes: &[usize]) -> Result<Vec<Vec<u8>>, String> {
    sizes.iter().enumerate().map(|(i, &n)| unsafe { b.bytes_mut(i, n) }.map(|s| s.to_vec()).ok_or_else(|| "not mapped".to_string())).collect()
}

fn length(b: &Buffer, n: usize) -> usize {
    unsafe { b.bytes_mut(1, n) }.map_or(99, |s| s.len())
}

fn sum(b: &Buffer, n: usize) -> u32 {
    unsafe { b.bytes_mut(1, n) }.map_or(0, |s| s.iter().map(|x| *x as u32).sum())
}

fn summed(b: &Buffer, n: usize) -> Option<u32> {
    unsafe { b.bytes_mut(1, n) }.map(|s| s.iter().map(|x| *x as u32).sum())
}

fn filled(b: &Buffer, n: usize, with: u8) -> bool {
    unsafe { b.bytes_mut(2, n) }.map_or(false, |s| {
        s.fill(with);
        true
    })
}

fn main() {
    let b = Buffer { base: unsafe { alloc_zeroed(Layout::from_size_align(16, 8).unwrap()) }, size: 16 };
    println!("{} {}", filled(&b, 3, 7), filled(&b, 30, 9));
    println!("{:?} {:?} {:?}", direct(&b), told(&b, 4), told(&b, 40));
    println!("{:?} {:?} {:?}", each(&b, &[2, 20]), each_told(&b, &[2, 4]), each_told(&b, &[2, 20]));
    println!("{} {} {} {} {:?} {:?}", length(&b, 5), length(&b, 50), sum(&b, 3), sum(&b, 30), summed(&b, 6), summed(&b, 60));
}
