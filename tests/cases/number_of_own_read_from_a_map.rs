// A small `Copy` struct read out of a map by its key, followed from one to the next: tiff's `IfdCycles`.
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Id(usize);

struct Cycles {
    chains: HashMap<u64, Id>,
    union: HashMap<Id, Id>,
}

impl Cycles {
    fn nominal(&mut self, node: u64) -> Id {
        let id = self.chains[&node];
        let top = {
            let mut at = id;
            loop {
                let parent = self.union[&at];
                if parent == at {
                    break parent;
                }
                at = parent;
            }
        };
        if top != id {
            let mut at = id;
            loop {
                let parent = self.union[&at];
                if parent == top {
                    break;
                }
                self.union.insert(at, top);
                at = parent;
            }
        }
        top
    }
}

fn main() {
    let mut cycles = Cycles { chains: HashMap::new(), union: HashMap::new() };
    for i in 0..4usize {
        cycles.chains.insert(i as u64 * 10, Id(i));
        cycles.union.insert(Id(i), Id(i.saturating_sub(1)));
    }
    println!("{:?}", cycles.nominal(30));
    println!("{:?} {:?}", cycles.union[&Id(3)], cycles.union[&Id(2)]);
    println!("{:?}", cycles.nominal(0));
}
