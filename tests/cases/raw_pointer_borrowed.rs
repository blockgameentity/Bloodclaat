#[repr(C)]
#[derive(Clone, Copy)]
struct Params {
    image: u64,
    line: u64,
    flags: [u32; 4],
}

#[repr(C)]
struct Peb {
    parameters: *mut Params,
}

struct Frame {
    peb: *mut Peb,
}

impl Frame {
    fn peb(&self) -> *mut Peb {
        self.peb
    }
}

fn set(frame: &Frame, image: u64) {
    let params = unsafe { &mut *(*frame.peb()).parameters };
    params.image = image;
    params.line += image * 2;
    params.flags[2] = 7;
}

fn swap(to: *mut Params, from: *const Params, keep: bool) -> u64 {
    let d = unsafe { &mut *to };
    if keep {
        let image = d.image;
        *d = unsafe { *from };
        d.image = image;
    } else {
        *d = unsafe { *from };
    }
    d.image + d.line + d.flags[2] as u64
}

fn main() {
    let layout = std::alloc::Layout::from_size_align(std::mem::size_of::<Params>(), 8).unwrap();
    let first = unsafe { std::alloc::alloc_zeroed(layout) } as *mut Params;
    let second = unsafe { std::alloc::alloc_zeroed(layout) } as *mut Params;
    let holder = std::alloc::Layout::new::<Peb>();
    let peb = unsafe { std::alloc::alloc_zeroed(holder) } as *mut Peb;
    unsafe { (*peb).parameters = first };
    let frame = Frame { peb };
    set(&frame, 5);
    set(&frame, 3);
    unsafe { println!("{} {} {}", (*first).image, (*first).line, (*first).flags[2]) };
    unsafe { *second = Params { image: 100, line: 200, flags: [1, 2, 3, 4] } };
    println!("{}", swap(first, second, true));
    unsafe { println!("{} {}", (*first).image, (*first).line) };
    println!("{}", swap(first, second, false));
    unsafe { println!("{} {}", (*first).image, (*first).flags[3]) };
}
