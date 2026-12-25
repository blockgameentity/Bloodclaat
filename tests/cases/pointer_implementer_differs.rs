//! The blocks of a trait for `*const T` and `*mut T` are one type here: where their code differs,
//! neither may stand for the other.
//@ gap: whose trait's blocks for `*const` and `*mut` pointers differ
trait Kind: Copy {
    fn kind<X>(self) -> u32;
}

impl<T> Kind for *const T {
    fn kind<X>(self) -> u32 {
        1
    }
}

impl<T> Kind for *mut T {
    fn kind<X>(self) -> u32 {
        2
    }
}

fn through<K: Kind>(k: K) -> u32 {
    k.kind::<u8>()
}

pub fn run() -> String {
    let mut n = 7u32;
    let m: *mut u32 = &mut n;
    format!("{} {}", through(m as *const u8), through(m))
}
