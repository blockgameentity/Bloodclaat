use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq)]
enum State {
    Vram,
    Reading,
    Out,
}

struct Set {
    g: HashMap<u64, State>,
}

impl Set {
    fn evacuate(&mut self, keep: impl Fn(u64) -> bool) -> Vec<u64> {
        let mut v = Vec::new();
        for (g, e) in self.g.iter_mut() {
            if *e == State::Vram && !keep(*g) {
                *e = State::Reading;
                v.push(*g);
            }
        }
        v.sort();
        v
    }
}

fn main() {
    let mut s = Set { g: HashMap::new() };
    for i in 0..6 {
        s.g.insert(i, if i % 3 == 0 { State::Out } else { State::Vram });
    }
    println!("{:?}", s.evacuate(|g| g == 4));
    println!("{:?}", s.evacuate(|_| false));
}
