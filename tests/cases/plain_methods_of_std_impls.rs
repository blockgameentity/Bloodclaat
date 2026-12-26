// Impls of std's traits whose methods are plain ones of the type: descriptors as numbers, as inotify's
// `FdGuard`, a `BufRead` as flate2's `CrcReader`, a `BuildHasher` as rustc-hash's, `nth_back` as indexmap's.
use std::hash::{BuildHasher, Hasher};
use std::io::{BufRead, Read};
use std::os::fd::{AsRawFd, FromRawFd, IntoRawFd, RawFd};

struct Guard {
    fd: RawFd,
    uses: u32,
}

impl AsRawFd for Guard {
    fn as_raw_fd(&self) -> RawFd {
        self.fd
    }
}

impl IntoRawFd for Guard {
    fn into_raw_fd(mut self) -> RawFd {
        self.uses += 1;
        self.fd * 100 + self.uses as RawFd
    }
}

impl FromRawFd for Guard {
    unsafe fn from_raw_fd(fd: RawFd) -> Self {
        Guard { fd, uses: 7 }
    }
}

struct Seeded(u64);

struct Sum(u64);

impl Hasher for Sum {
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 = self.0.wrapping_mul(31).wrapping_add(*b as u64);
        }
    }
    fn finish(&self) -> u64 {
        self.0
    }
}

impl BuildHasher for Seeded {
    type Hasher = Sum;
    fn build_hasher(&self) -> Sum {
        Sum(self.0)
    }
}

struct Part {
    bytes: Vec<u8>,
    at: usize,
    asked: u32,
}

impl Read for Part {
    fn read(&mut self, into: &mut [u8]) -> std::io::Result<usize> {
        let n = into.len().min(self.bytes.len() - self.at);
        into[..n].copy_from_slice(&self.bytes[self.at..self.at + n]);
        self.at += n;
        Ok(n)
    }
}

impl BufRead for Part {
    fn fill_buf(&mut self) -> std::io::Result<&[u8]> {
        self.asked += 1;
        Ok(&self.bytes[self.at..])
    }
    fn consume(&mut self, amt: usize) {
        self.at += amt;
    }
}

struct Down {
    from: u32,
    to: u32,
}

impl Iterator for Down {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        if self.from == self.to {
            return None;
        }
        self.from += 1;
        Some(self.from - 1)
    }
}

impl DoubleEndedIterator for Down {
    fn next_back(&mut self) -> Option<u32> {
        if self.from == self.to {
            return None;
        }
        self.to -= 1;
        Some(self.to)
    }
    fn nth_back(&mut self, n: usize) -> Option<u32> {
        println!("nth_back {n}");
        self.to -= n as u32;
        self.next_back()
    }
}

fn main() {
    let g = unsafe { Guard::from_raw_fd(5) };
    println!("{} {}", g.as_raw_fd(), g.uses);
    println!("{}", g.into_raw_fd());
    let mut h = Seeded(3).build_hasher();
    h.write(b"ab");
    println!("{}", h.finish());
    let mut p = Part { bytes: vec![1, 2, 3, 4], at: 0, asked: 0 };
    println!("{:?}", p.fill_buf().unwrap());
    p.consume(3);
    println!("{:?}", p.fill_buf().unwrap());
    println!("{} {}", p.at, p.asked);
    let mut d = Down { from: 0, to: 10 };
    println!("{:?} {:?} {:?}", d.nth_back(2), d.next_back(), d.next());
}
