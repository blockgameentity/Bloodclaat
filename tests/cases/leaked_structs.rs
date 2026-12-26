// The PEB's loader lists: leaked structs of C that point at themselves.
#[repr(C)]
struct Entry { flink: *mut Entry, blink: *mut Entry }
#[repr(C)]
struct Ldr { length: u32, one: Entry, two: Entry }
#[repr(C)]
struct Peb { ldr: *mut Ldr, major: u32 }
fn zeroed<T>() -> Box<T> { unsafe { let l = std::alloc::Layout::new::<T>(); Box::from_raw(std::alloc::alloc_zeroed(l).cast()) } }
fn peb() -> *mut Peb {
    let peb: &mut Peb = Box::leak(zeroed());
    let ldr: &mut Ldr = Box::leak(zeroed());
    ldr.length = size_of::<Ldr>() as u32;
    for list in [&mut ldr.one, &mut ldr.two] {
        let at: *mut Entry = list;
        *list = Entry { flink: at, blink: at };
    }
    peb.ldr = ldr;
    peb.major = 10;
    peb
}
fn main() {
    let p = peb();
    unsafe {
        let l = (*p).ldr;
        println!("{} {}", (*p).major, (*l).length);
        println!("{}", (*l).one.flink == (*l).one.blink && (*l).one.flink != (*l).two.flink);
        println!("{}", (*l).two.flink == &raw mut (*l).two);
    }
}
