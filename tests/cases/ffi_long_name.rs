//! An intrinsic whose shim is named after more arguments than Blood takes in one name.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
unsafe fn sum() -> i32 {
    use std::arch::x86_64::*;
    let v = _mm256_set_epi8(
        1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32,
    );
    let mut out = [0i32; 8];
    unsafe { _mm256_storeu_si256(out.as_mut_ptr() as *mut __m256i, v) };
    out.iter().fold(0i32, |a, b| a.wrapping_add(*b))
}

pub fn run() -> String {
    format!("{}", unsafe { sum() })
}
