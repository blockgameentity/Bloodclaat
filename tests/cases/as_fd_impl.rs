use std::fs::File;
use std::os::fd::{AsFd, AsRawFd, BorrowedFd, FromRawFd, OwnedFd};

struct Holder {
    file: File,
}

struct Std {
    n: u32,
}

impl AsFd for Holder {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.file.as_fd()
    }
}

impl AsFd for Std {
    fn as_fd(&self) -> BorrowedFd<'_> {
        unsafe { BorrowedFd::borrow_raw(self.n as i32) }
    }
}

fn number<F: AsFd>(f: &F) -> i32 {
    f.as_fd().as_raw_fd()
}

fn main() {
    let h = Holder { file: File::open("/dev/null").unwrap() };
    println!("{}", number(&h) > 2);
    let s = Std { n: 1 };
    println!("{} {}", number(&s), s.as_fd().as_raw_fd());
}
