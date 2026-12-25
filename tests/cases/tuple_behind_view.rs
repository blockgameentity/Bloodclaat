struct One<V> {
    start: u64,
    value: V,
}

impl<V: Clone> One<V> {
    fn get(&self, at: u64) -> Option<(&u64, &V)> {
        if at >= self.start {
            Some((&self.start, &self.value))
        } else {
            None
        }
    }
}

fn base(m: &One<(u64, u64)>, at: u64) -> u64 {
    if let Some((start, &(_, device))) = m.get(at) {
        let result = device + (at - start);
        return result;
    }
    0
}

fn whole(m: &One<(u64, u64)>, at: u64) -> Option<(u64, u64)> {
    m.get(at).map(|(s, &(a, _))| (*s, a))
}

fn main() {
    let m = One { start: 3, value: (7u64, 100u64) };
    println!("{} {}", base(&m, 5), base(&m, 1));
    println!("{:?} {:?}", whole(&m, 4), whole(&m, 0));
}
