// A trait's method that makes a value by `Default::default()`, whose own `default` asks the processor what it can do and
// keeps the function for it: simd_adler32.
#[derive(Clone)]
pub struct Sum {
    a: u32,
    update: fn(u32, &[u8]) -> u32,
}

fn plain(a: u32, data: &[u8]) -> u32 {
    data.iter().fold(a, |a, b| a.wrapping_mul(3).wrapping_add(*b as u32))
}

#[cfg(target_arch = "x86_64")]
mod wide {
    use std::arch::x86_64::*;

    pub fn get() -> Option<fn(u32, &[u8]) -> u32> {
        if std::is_x86_feature_detected!("sse2") { Some(update) } else { None }
    }

    fn update(a: u32, data: &[u8]) -> u32 {
        unsafe { inner(a, data) }
    }

    #[target_feature(enable = "sse2")]
    unsafe fn inner(a: u32, data: &[u8]) -> u32 {
        let mut one = _mm_cvtsi32_si128(a as i32);
        for b in data {
            let twice = _mm_add_epi32(one, one);
            one = _mm_add_epi32(_mm_add_epi32(one, twice), _mm_cvtsi32_si128(*b as i32));
        }
        _mm_cvtsi128_si32(one) as u32
    }
}

#[cfg(not(target_arch = "x86_64"))]
mod wide {
    pub fn get() -> Option<fn(u32, &[u8]) -> u32> {
        None
    }
}

impl Default for Sum {
    fn default() -> Self {
        Sum { a: 1, update: wide::get().unwrap_or(plain) }
    }
}

impl Sum {
    pub fn new() -> Self {
        Default::default()
    }

    pub fn write(&mut self, data: &[u8]) {
        self.a = (self.update)(self.a, data);
    }
}

pub trait Summed {
    fn sum(&self) -> u32;
}

impl Summed for &[u8] {
    fn sum(&self) -> u32 {
        let mut s = Sum::new();
        s.write(self);
        s.a
    }
}

impl Summed for str {
    fn sum(&self) -> u32 {
        self.as_bytes().sum()
    }
}

impl<const N: usize> Summed for [u8; N] {
    fn sum(&self) -> u32 {
        (&self[..]).sum()
    }
}

pub fn sum<H: Summed + ?Sized>(of: &H) -> u32 {
    of.sum()
}

fn main() {
    println!("{}", sum(&b"hello there".as_slice()));
    println!("{} {} {}", sum("hello there"), sum(b"hi"), sum(b"hey"));
    println!("{}", plain(1, b"hi"));
}
