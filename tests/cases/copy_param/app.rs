trait Take {
    fn take(self) -> u64;
}

#[derive(Clone, Copy)]
struct Small(u64);

impl Take for Small {
    fn take(self) -> u64 {
        self.0
    }
}

fn twice<T: Take + Copy>(t: T) -> u64 {
    t.take() + t.take()
}

struct Wrap<T>(T);

impl<T: Copy> Wrap<T> {
    fn get(self) -> T {
        self.0
    }
}

unsafe fn blank<T>(to: *mut T) {
    let _ = to;
}

fn both<T: Copy>(t: T) -> (T, T) {
    (Wrap(t).get(), Wrap(t).get())
}

unsafe fn put<T>(to: *mut u8, v: u8) {
    unsafe { *to.cast::<T>().cast::<u8>() = v }
}

pub fn run() -> String {
    let (a, b) = both(Small(3));
    let mut x = 0u8;
    unsafe { put::<u32>(&mut x, 9) }
    unsafe { blank(&mut x as *mut u8) }
    format!("{} {} {}", twice(a), b.0, x)
}
