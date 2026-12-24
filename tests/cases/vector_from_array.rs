//! An array of unsigned integers transmuted to a vector of the same size.

#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::{__m128i, __m256i, _mm_cvtsi128_si64, _mm_unpackhi_epi64};

fn words(v: __m128i) -> (u64, u64) {
    // SAFETY: SSE2 is part of x86-64.
    unsafe { (_mm_cvtsi128_si64(v) as u64, _mm_cvtsi128_si64(_mm_unpackhi_epi64(v, v)) as u64) }
}

fn main() {
    let mut bytes = [0u8; 16];
    for (i, b) in bytes.iter_mut().enumerate() {
        *b = i as u8 * 17;
    }
    // SAFETY: any bits are a vector.
    let a: __m128i = unsafe { std::mem::transmute(bytes) };
    println!("{:?}", words(a));
    let b: __m128i = unsafe { std::mem::transmute([1u32, 0x8000_0000, 3, 4]) };
    println!("{:?}", words(b));
    let c: __m128i = unsafe { std::mem::transmute([u64::MAX, 7]) };
    println!("{:?}", words(c));
}
