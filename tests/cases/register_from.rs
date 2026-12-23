// `.into()` of a `BorrowedFd` and of each kind of raw pointer finds its own impl.
use std::marker::PhantomData;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd};

trait Num {}
struct A0;
struct A1;
impl Num for A0 {}
impl Num for A1 {}

struct Reg<'a, N: Num> {
    raw: usize,
    mark: PhantomData<(&'a (), N)>,
}

impl<'a, N: Num> From<BorrowedFd<'a>> for Reg<'a, N> {
    fn from(fd: BorrowedFd<'a>) -> Self {
        Reg { raw: fd.as_raw_fd() as usize, mark: PhantomData }
    }
}

fn number<'a, N: Num>(n: i32) -> Reg<'a, N> {
    Reg { raw: n as usize, mark: PhantomData }
}

fn two(a: Reg<'_, A0>, b: Reg<'_, A1>) -> usize {
    a.raw * 10 + b.raw
}

macro_rules! call {
    ($a:expr, $b:expr) => {
        two($a.into(), $b.into())
    };
}

fn go(fd: BorrowedFd<'_>) -> usize {
    call!(fd, number(4))
}

struct Word(u64);

impl<T> From<*mut T> for Word {
    fn from(_: *mut T) -> Self {
        Word(1)
    }
}

impl<T> From<*const T> for Word {
    fn from(_: *const T) -> Self {
        Word(2)
    }
}

fn main() {
    let out = std::io::stdout();
    println!("{}", go(out.as_fd()));
    let mut x = 5u32;
    let m: *mut u32 = &mut x;
    let c: *const u32 = &x;
    let (a, b): (Word, Word) = (m.into(), c.into());
    println!("{} {}", a.0, b.0);
}
