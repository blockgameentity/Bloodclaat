// A `Copy` struct of a slice that a parameter is, converted into another with `into`, as ring's AsChunks<8> into AsChunks<4>.
#[derive(Clone, Copy)]
pub struct AsChunks<'a, T, const N: usize>(&'a [T]);

impl<'a, T, const N: usize> AsChunks<'a, T, N> {
    pub fn as_flattened(&self) -> &[T] {
        self.0
    }
    pub fn len(&self) -> usize {
        self.0.len() / N
    }
}

impl<'a, T> From<AsChunks<'a, T, 8>> for AsChunks<'a, T, 4> {
    fn from(as_2x: AsChunks<'a, T, 8>) -> Self {
        Self(as_2x.0)
    }
}

fn by_four(a: &[u64], n: AsChunks<u64, 4>) -> u64 {
    a[0] + n.len() as u64 + n.as_flattened()[7]
}

fn by_eight(a: AsChunks<u64, 8>, m: AsChunks<u64, 8>) -> u64 {
    by_four(a.as_flattened(), m.into()) + m.len() as u64
}

pub fn run() -> String {
    let a = [3u64; 8];
    let m: Vec<u64> = (0..16).collect();
    format!("{} {}", by_eight(AsChunks(&a), AsChunks(&m)), by_eight(AsChunks(&m), AsChunks(&a)))
}
