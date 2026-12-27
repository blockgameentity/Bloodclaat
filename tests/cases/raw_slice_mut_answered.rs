// Functions that answer a `&mut [T]` of memory they reach by its address, alone or in an `Option`, and what callers do with it.
use std::alloc::{alloc_zeroed, Layout};
use std::slice;

struct Buffer {
    base: *mut u8,
    size: u64,
    mapped: bool,
}

impl Buffer {
    fn pointer(&self) -> Option<*mut u8> {
        self.mapped.then_some(self.base)
    }

    unsafe fn bytes_mut(&self, offset: u64, len: u64) -> Option<&mut [u8]> {
        let base = self.pointer()?;
        if offset.checked_add(len)? > self.size {
            return None;
        }
        Some(unsafe { slice::from_raw_parts_mut(base.add(offset as usize), len as usize) })
    }

    fn whole(&mut self) -> &mut [u8] {
        if !self.mapped {
            return &mut [];
        }
        unsafe { slice::from_raw_parts_mut(self.base, self.size as usize) }
    }

    fn part(&self, len: usize) -> Option<&mut [u16]> {
        (len as u64 * 2 <= self.size).then(|| unsafe { slice::from_raw_parts_mut(self.base.cast::<u16>(), len) })
    }
}

fn upload(b: &Buffer, data: &[u8]) -> Result<usize, String> {
    let dst = unsafe { b.bytes_mut(1, data.len() as u64) }.ok_or("not mapped")?;
    dst.copy_from_slice(data);
    let again = unsafe { b.bytes_mut(0, 2) }.ok_or_else(|| "not mapped".to_string())?;
    again[0] = 7;
    again[1] ^= 1;
    Ok(dst.iter().map(|b| *b as usize).sum())
}

fn fill(out: &mut [u16], with: u16) -> usize {
    for (i, w) in out.iter_mut().enumerate() {
        *w = with + i as u16;
    }
    out.len()
}

fn main() {
    let base = unsafe { alloc_zeroed(Layout::from_size_align(8, 8).unwrap()) };
    let mut b = Buffer { base, size: 8, mapped: true };
    println!("{:?}", upload(&b, &[1, 2, 3]));
    println!("{:?}", upload(&b, &[1; 8]));
    println!("{:?} {}", b.whole().to_vec(), b.whole().contains(&3));
    let Some(words) = b.part(3) else { panic!("no words") };
    println!("{} {}", fill(words, 300), words[2]);
    if let Some(w) = b.part(2) {
        w[1] = 9;
        println!("{:?}", &w[..]);
    }
    println!("{}", b.part(9).is_none());
    println!("{} {}", fill(b.part(4).unwrap(), 1), b.whole()[6]);
    for (i, x) in b.whole().iter().enumerate() {
        print!("{i}:{x} ");
    }
    println!();
    b.whole()[5] = 200;
    println!("{:?}", b.whole());
    b.mapped = false;
    println!("{:?} {:?}", upload(&b, &[1]), b.whole().len());
}
