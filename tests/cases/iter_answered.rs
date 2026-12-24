fn pair(v: &[u32]) -> (u32, u32) {
    (v[0], v.len() as u32)
}

fn tupled(v: &[u32]) -> impl Iterator<Item = u32> + '_ {
    let (low, len) = (v[0], v.len() as u32);
    let (a, b) = pair(v);
    v.iter().copied().filter(move |x| *x > low && *x < len + a + b)
}

fn nested(v: &[u32]) -> u32 {
    fn odd(v: &[u32]) -> impl Iterator<Item = u32> + '_ {
        v.iter().filter(|x| **x % 2 == 1).map(|&x| x)
    }
    let mut out = Vec::new();
    out.extend(odd(v));
    out.iter().sum()
}

pub fn run() -> String {
    let v = [1u32, 2, 3, 4, 5, 6];
    let a: Vec<u32> = tupled(&v).collect();
    format!("{a:?} {}", nested(&v))
}
