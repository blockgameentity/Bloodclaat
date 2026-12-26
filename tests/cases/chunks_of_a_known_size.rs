//! `chunks_exact_mut` of a size that is a constant of the compiler's, as fastrand's `fill`.

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0
    }

    fn fill(&mut self, slice: &mut [u8]) {
        let mut chunks = slice.chunks_exact_mut(core::mem::size_of::<u64>());
        for chunk in chunks.by_ref() {
            let n = self.next().to_ne_bytes();
            chunk.copy_from_slice(&n);
        }
        let remainder = chunks.into_remainder();
        if !remainder.is_empty() {
            let n = self.next().to_ne_bytes();
            remainder.copy_from_slice(&n[..remainder.len()]);
        }
    }
}

pub fn run() -> String {
    let mut out = String::new();
    for len in [0, 7, 8, 21] {
        let mut bytes = vec![0u8; len];
        let mut rng = Rng(5);
        rng.fill(&mut bytes);
        out.push_str(&format!("{bytes:?} "));
    }
    out
}
