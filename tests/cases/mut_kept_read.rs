struct Paired { here: Vec<(u64, u64)> }
impl Paired {
    fn copy_into(&mut self, into: &mut Vec<u64>) {
        for (count, seen) in self.here.iter_mut().map(|p| (&p.0, &mut p.1)) {
            into.push(seen.clone() + *count);
        }
    }
}

fn main() {
    let mut p = Paired { here: vec![(1, 10), (2, 20)] };
    let mut into = Vec::new();
    p.copy_into(&mut into);
    let mut x = 3u64;
    let read = {
        let t = (&mut x, 2u64);
        *t.0 + t.1
    };
    let mut y = 4u64;
    let o = Some(&mut y);
    let seen = if let Some(v) = o { *v + 1 } else { 0 };
    println!("{:?} {read} {seen}", into);
}
