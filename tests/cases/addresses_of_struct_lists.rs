use std::ffi::c_void;

unsafe extern "C" {
    fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> i32;
    fn write(fd: i32, from: *const c_void, n: usize) -> isize;
}

#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct Handle(pub u64);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Entry {
    pub small: u8,
    pub wide: u64,
    pub short: u16,
    pub handle: Handle,
    pub word: u32,
}

fn entry(n: u8) -> Entry {
    Entry { small: n, wide: n as u64 * 1000, short: 7, handle: Handle(n as u64 + 40), word: 9 }
}

/// Reads the elements back through the address, as C would.
fn sum(entries: &[Entry]) -> u64 {
    let base = entries.as_ptr() as *const u8;
    let mut total = 0;
    for i in 0..entries.len() {
        unsafe {
            let at = base.add(i * std::mem::size_of::<Entry>());
            total += *at as u64;
            total += *(at.add(8) as *const u64);
            total += *(at.add(16) as *const u16) as u64;
            total += *(at.add(24) as *const u64);
            total += *(at.add(32) as *const u32) as u64;
        }
    }
    total
}

fn handles(list: &[Handle]) -> i32 {
    let want = [3u64, 5, 8];
    unsafe { memcmp(list.as_ptr() as *const c_void, want.as_ptr() as *const c_void, 24) }
}

fn main() {
    let entries = [entry(1), entry(2), entry(3)];
    println!("{}", sum(&entries));
    let mut list = Vec::new();
    for n in 0..20 {
        list.push(entry(n));
    }
    println!("{} {}", sum(&list), list.len());
    let mut held = vec![Handle(3), Handle(5), Handle(8)];
    println!("{}", handles(&held) == 0);
    held[2] = Handle(9);
    println!("{}", handles(&held) == 0);
    println!("{}", held[0].0);
}
