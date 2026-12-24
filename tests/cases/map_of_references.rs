// A field of what a map of references answers.
use std::collections::HashMap;

struct Phi {
    value: u32,
    args: Vec<u32>,
}

struct Defs<'a> {
    phis: HashMap<u32, &'a Phi>,
}

impl<'a> Defs<'a> {
    fn new(p: &'a [Phi]) -> Self {
        let mut phis = HashMap::new();
        for ph in p {
            phis.insert(ph.value, ph);
        }
        Self { phis }
    }

    fn sum(&self, v: u32) -> u32 {
        let (mut out, mut todo) = (0, vec![v]);
        while let Some(v) = todo.pop() {
            match self.phis.get(&v) {
                Some(ph) => todo.extend(ph.args.iter().copied()),
                None => out += v,
            }
        }
        out
    }
}

fn main() {
    let phis = vec![Phi { value: 1, args: vec![2, 3] }, Phi { value: 3, args: vec![10, 20] }];
    println!("{}", Defs::new(&phis).sum(1));
}
