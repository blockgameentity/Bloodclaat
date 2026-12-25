//@ gap: a `&mut` kept as a value, which would be a copy
fn main() {
    let mut here: Vec<(u64, (u64, u64))> = vec![(5, (1, 2))];
    for (count, seen) in here.iter_mut().map(|p| (&p.0, &mut p.1)) { seen.1 += *count; }
    let mut x = 1u64;
    let mut y = 1u64;
    let mut z = vec![1u64];
    {
        let t = (&mut x, 2u64);
        *t.0 += 1;
        let o = Some(&mut y);
        if let Some(v) = o { *v += 1; }
        let all = vec![&mut z];
        for a in all { a.push(2); }
    }
    let mut two = [(5u64, 1u64)];
    mapped(&mut two);
    println!("{:?} {} {} {:?} {:?}", here, x, y, z, two);
}

#[allow(dead_code)]
fn mapped(here: &mut [(u64, u64)]) {
    for x in here.iter_mut().map(|p| &mut p.1) { *x += 10; }
}

#[allow(dead_code)]
struct Paired { here: Vec<(u64, u64)> }
#[allow(dead_code)]
impl Paired {
    // Only read through what is kept: a copy does, and there is no gap.
    fn copy_into(&mut self, into: &mut Vec<u64>) {
        for (count, seen) in self.here.iter_mut().map(|p| (&p.0, &mut p.1)) {
            into.push(seen.clone() + *count);
        }
    }
}
