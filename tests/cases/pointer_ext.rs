//! An extension trait implemented for every `*const T`.
trait Pointer {
    fn address(self) -> usize;
}

impl<T> Pointer for *const T {
    fn address(self) -> usize {
        self as usize
    }
}

fn low(p: *const u8) -> usize {
    p.address() % 1
}

pub fn run() -> String {
    let x = 7u8;
    format!("{}\n", low(&x as *const u8))
}
