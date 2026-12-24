fn split(xs: &[(u64, bool)]) -> (usize, usize, usize) {
    let (mut yes, mut no, mut all): (Vec<(u64, bool)>, Vec<(u64, bool)>, Vec<u64>) = Default::default();
    for &(va, on) in xs {
        if on {
            yes.push((va, on));
        } else {
            no.push((va, on));
        }
        all.push(va);
    }
    (yes.len(), no.len(), all.len())
}

fn main() {
    let (a, b, c) = split(&[(1, true), (2, false), (3, true)]);
    println!("{a} {b} {c}");
}
