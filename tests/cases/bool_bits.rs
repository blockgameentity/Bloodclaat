fn loud(n: &mut u32, v: bool) -> bool {
    *n += 1;
    v
}

pub fn run() -> String {
    let mut n = 0;
    let (a, b) = (true, false);
    let x = a | b;
    let y = a & b;
    let z = a ^ b;
    let w = loud(&mut n, true) | loud(&mut n, false);
    let v = loud(&mut n, false) & loud(&mut n, true);
    let u = if a | b && !(a ^ a) { 1 } else { 2 };
    let mut flag = false;
    flag |= a;
    flag &= loud(&mut n, true);
    flag ^= b;
    let mut off = false;
    off &= loud(&mut n, true);
    off |= loud(&mut n, false);
    format!("{x} {y} {z} {w} {v} {u} {flag} {off} {n}")
}
