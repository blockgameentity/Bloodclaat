//! A generic function that calls `T::read` of a trait `Tr<P>` which needs effects: its copy has to
//! name `P` as well as `T`, here two of them for one `T`, one from a caller that is itself a copy.
trait Tr<P> {
    fn read(p: P) -> Self;
}

struct Read(u32);

struct Small {
    n: u32,
}

struct Big {
    n: u64,
}

impl Tr<*const Small> for Read {
    fn read(p: *const Small) -> Read {
        Read(unsafe { (*p).n } + 1)
    }
}

impl Tr<*const Big> for Read {
    fn read(p: *const Big) -> Read {
        Read(unsafe { (*p).n } as u32 + 100)
    }
}

fn read<P, T: Tr<P>>(p: P) -> T {
    Tr::read(p)
}

fn twice<P: Copy, T: Tr<P>>(p: P) -> (T, T) {
    (read(p), read(p))
}

unsafe extern "C" {
    fn malloc(n: usize) -> *mut u8;
}

pub fn run() -> String {
    let small = unsafe { malloc(std::mem::size_of::<Small>()) } as *mut Small;
    unsafe { (*small).n = 3 };
    let big = unsafe { malloc(std::mem::size_of::<Big>()) } as *mut Big;
    unsafe { (*big).n = 5 };
    let a: Read = read(small as *const Small);
    let b: Read = read(big as *const Big);
    let (c, d): (Read, Read) = twice(small as *const Small);
    let (e, f): (Read, Read) = twice(big as *const Big);
    format!("{} {} {} {} {} {}", a.0, b.0, c.0, d.0, e.0, f.0)
}
