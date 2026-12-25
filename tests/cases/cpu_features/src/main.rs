//! A backend picked by what the processor says it has, as the hashing crates do: both give the same
//! answers, so the output does not depend on which one runs. What the program itself asks by `cpuid`
//! is the processor's answer.

use core::arch::x86_64::{__cpuid, __cpuid_count, _xgetbv};

cpufeatures::new!(sha_ni, "sha", "sse2", "ssse3", "sse4.1");
cpufeatures::new!(wide, "avx2", "bmi2");

fn rounds(state: u32, block: &[u8]) -> u32 {
    block.iter().fold(state, |s, &b| s.rotate_left(5) ^ u32::from(b).wrapping_mul(0x9e37_79b9))
}

fn unrolled(state: u32, block: &[u8]) -> u32 {
    let mut s = state;
    for &b in block {
        s = s.rotate_left(5) ^ u32::from(b).wrapping_mul(0x9e37_79b9);
    }
    s
}

fn compress(state: u32, block: &[u8]) -> u32 {
    if sha_ni::get() || wide::get() {
        unrolled(state, block)
    } else {
        rounds(state, block)
    }
}

/// The vendor, the model and features of leaf 1, where the signal's saved state holds the YMM
/// registers, and which states the system saves. The number of the core asking is left out.
fn processor() {
    let zero = unsafe { __cpuid(0) };
    let mut vendor = Vec::new();
    for word in [zero.ebx, zero.edx, zero.ecx] {
        vendor.extend_from_slice(&word.to_le_bytes());
    }
    println!("{} {}", String::from_utf8_lossy(&vendor), zero.eax);
    let one = unsafe { __cpuid(1) };
    println!("{:08x} {:06x} {:08x} {:08x}", one.eax, one.ebx & 0x00ff_ffff, one.ecx, one.edx);
    let ymm = unsafe { __cpuid_count(0xD, 2) };
    println!("{} {}", ymm.eax, ymm.ebx);
    if one.ecx & (1 << 27) != 0 {
        println!("{:x}", unsafe { _xgetbv(0) });
    }
}

fn main() {
    processor();
    let token = sha_ni::init();
    println!("asked twice alike: {}", token.get() == sha_ni::get());
    let text = b"the quick brown fox jumps over the lazy dog";
    let mut state = 1;
    for block in text.chunks(8) {
        state = compress(state, block);
    }
    println!("{state:08x}");
}
