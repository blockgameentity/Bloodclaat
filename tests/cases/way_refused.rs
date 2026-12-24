//@ gap: a `&mut` that a function picks, used other than by
struct Store {
    vals: Vec<u64>,
    other: u64,
}

impl Store {
    fn pick(&mut self, k: usize) -> Option<&mut u64> {
        if k == 9 {
            return Some(&mut self.other);
        }
        if k < self.vals.len() {
            return Some(&mut self.vals[k]);
        }
        None
    }
}

fn main() {
    let mut s = Store { vals: vec![1], other: 2 };
    let Some(x) = s.pick(0) else { return };
    *x += 1;
    println!("{}", s.pick(9).is_some());
}
