#[repr(C)]
struct Teb {
    blocks: [*mut u8; 8],
    count: u64,
}

fn detach(teb: *mut Teb, i: usize) -> usize {
    let block = std::mem::replace(unsafe { &mut (*teb).blocks[i] }, std::ptr::null_mut());
    block as usize
}

fn bump(teb: *mut Teb, by: u64) -> u64 {
    let before = unsafe { std::mem::replace(&mut (*teb).count, by) };
    before + unsafe { std::mem::take(&mut (*teb).count) }
}

fn main() {
    let layout = std::alloc::Layout::new::<Teb>();
    let teb = unsafe { std::alloc::alloc_zeroed(layout) } as *mut Teb;
    unsafe {
        (*teb).blocks[3] = 64 as *mut u8;
        (*teb).count = 5;
    }
    println!("{} {}", detach(teb, 3), detach(teb, 3));
    println!("{}", bump(teb, 9));
    println!("{}", unsafe { (*teb).count });
    unsafe { std::alloc::dealloc(teb as *mut u8, layout) };
}
