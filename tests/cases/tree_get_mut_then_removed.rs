//! A `get_mut` of a `BTreeMap` whose borrow ends before the rest of the body looks at the map again.

use std::collections::BTreeMap;

#[derive(Debug)]
struct Tex {
    va: u64,
    len: u64,
    lost: bool,
}

struct Exec {
    texs: BTreeMap<u64, Tex>,
    released: u64,
}

impl Exec {
    fn restore(&mut self, id: u64, fails: bool) -> bool {
        let Some(t) = self.texs.get_mut(&id) else { return false };
        if t.lost {
            return false;
        }
        let (va, len) = (t.va, t.len);
        if fails {
            t.lost = true;
            self.released += len;
            return false;
        }
        let gone = self.texs.remove(&id).expect("present");
        self.released += gone.len + va;
        true
    }

    fn tick(&mut self, ids: &[u64]) {
        for id in ids {
            let Some(t) = self.texs.get_mut(id) else { continue };
            if t.lost {
                continue;
            }
            t.va += 1;
            if t.va > 100 {
                break;
            }
            println!("ticked {}", t.va);
            let sum: u64 = self.texs.values().map(|x| x.va).sum();
            println!("sum {sum} of {}", self.texs.len());
        }
    }

    fn release(&mut self, id: u64) {
        let Some(t) = self.texs.get_mut(&id) else { return };
        t.len /= 2;
        if t.len > 0 {
            return;
        }
        let removed = self.texs.remove(&id);
        println!("removed {removed:?}, {} left", self.texs.len());
    }
}

fn main() {
    let mut texs = BTreeMap::new();
    for id in 1..4 {
        texs.insert(id, Tex { va: id * 10, len: id, lost: false });
    }
    let mut e = Exec { texs, released: 0 };
    println!("{} {} {}", e.restore(1, true), e.restore(1, false), e.restore(9, false));
    println!("{} {}", e.restore(2, false), e.released);
    e.release(3);
    e.release(3);
    e.release(3);
    e.texs.insert(5, Tex { va: 100, len: 1, lost: false });
    e.tick(&[3, 7, 5, 3]);
    println!("{:?}", e.texs);
}
