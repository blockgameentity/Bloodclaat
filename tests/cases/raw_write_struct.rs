#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct Info {
    size: u64,
    kind: u32,
    flags: [u16; 3],
}

fn put(out: *mut Info, size: u64) {
    let info = Info { size, kind: 7, flags: [1, 2, 3] };
    unsafe { out.write(info) };
}

fn fill(out: *mut Info) {
    unsafe {
        out.add(1).write(Info { size: (*out).size * 2, kind: 9, flags: [4, 5, 6] });
    }
}

fn main() {
    let layout = std::alloc::Layout::new::<[Info; 2]>();
    let at = unsafe { std::alloc::alloc_zeroed(layout) } as *mut Info;
    put(at, 21);
    fill(at);
    for i in 0..2 {
        let v = unsafe { *at.add(i) };
        println!("{:?}", v);
    }
    unsafe { std::alloc::dealloc(at as *mut u8, layout) };
}
