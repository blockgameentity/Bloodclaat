use std::arch::x86_64::*;

#[derive(Debug)]
struct Lanes {
    short: __m128i,
    long: __m256i,
}

struct Needle {
    wide: __m256i,
    narrow: __m128i,
}

unsafe fn find(p: *const u8, len: usize, byte: u8) -> Option<usize> {
    let needle = unsafe { _mm_set1_epi8(byte as i8) };
    let mut at = 0;
    while at + 16 <= len {
        unsafe {
            let chunk = _mm_loadu_si128(p.add(at) as *const __m128i);
            let mask = _mm_movemask_epi8(_mm_cmpeq_epi8(chunk, needle));
            if mask != 0 {
                return Some(at + mask.trailing_zeros() as usize);
            }
        }
        at += 16;
    }
    None
}

#[target_feature(enable = "avx2")]
unsafe fn wide(n: &Needle, p: *const u8) -> (i32, i32) {
    unsafe {
        let chunk = _mm256_loadu_si256(p as *const __m256i);
        let hits = _mm256_cmpeq_epi8(chunk, n.wide);
        let low = _mm_cmpeq_epi8(_mm_loadu_si128(p as *const __m128i), n.narrow);
        (_mm256_movemask_epi8(hits), _mm_movemask_epi8(low))
    }
}

fn shuffled(a: u32, b: u32, c: u32, d: u32) -> (i32, i32) {
    unsafe {
        let v = _mm_set_epi32(a as i32, b as i32, c as i32, d as i32);
        let s = _mm_shuffle_epi32::<0x1B>(v);
        let t = _mm_srli_epi32::<4>(s);
        (_mm_cvtsi128_si32(s), _mm_cvtsi128_si32(t))
    }
}

pub fn run() -> String {
    let mut out = String::new();
    unsafe {
        let layout = std::alloc::Layout::new::<[u64; 8]>();
        let p = std::alloc::alloc(layout);
        for i in 0..64 {
            *p.add(i) = (i % 23) as u8;
        }
        out.push_str(&format!("{:?} {:?} {:?}\n", find(p, 64, 5), find(p, 64, 22), find(p, 64, 99)));
        let n = Needle { wide: _mm256_set1_epi8(3), narrow: _mm_set1_epi8(7) };
        let has = std::arch::is_x86_feature_detected!("avx2");
        if has {
            out.push_str(&format!("{:?}\n", wide(&n, p)));
        }
        out.push_str(&format!("{has}\n"));
        std::alloc::dealloc(p, layout);
    }
    out.push_str(&format!("{:?}\n", unsafe { Lanes { short: _mm_set_epi64x(-1, 2), long: _mm256_set1_epi8(3) } }));
    out.push_str(&format!("{:?}\n", shuffled(160, 320, 480, 640)));
    out
}
