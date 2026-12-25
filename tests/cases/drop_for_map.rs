//! A `for` over a map or over `enumerate` of a list, taken by value: what a turn does not keep ends
//! with the turn, and what was not reached ends when the loop is left.

use std::collections::BTreeMap;

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn map(base: u32) -> BTreeMap<u32, Noisy> {
    (0..4).map(|i| (i, Noisy(base + i))).collect()
}

fn replaced(objects: &mut BTreeMap<u32, Noisy>, changes: BTreeMap<u32, Option<Noisy>>) {
    for (key, next) in changes {
        match next {
            Some(next) => {
                objects.insert(key, next);
            }
            None => {
                objects.remove(&key);
            }
        }
    }
}

fn left(stop: u32) -> u32 {
    for (key, value) in map(30) {
        if key == stop {
            println!("return at {}", value.0);
            return key;
        }
        println!("turn {key}");
    }
    9
}

fn main() {
    let mut kept = Vec::new();
    for (key, value) in map(10) {
        if key == 1 {
            kept.push(value);
            continue;
        }
        if key == 2 {
            break;
        }
        println!("saw {}", value.0);
    }
    println!("kept {}", kept.len());
    let mut objects = map(20);
    let mut changes = BTreeMap::new();
    changes.insert(1, None);
    changes.insert(2, Some(Noisy(99)));
    replaced(&mut objects, changes);
    println!("replaced");
    println!("{}", left(1));
    println!("{}", left(7));
    let list: Vec<(bool, Noisy)> = vec![(true, Noisy(41)), (false, Noisy(42)), (true, Noisy(43))];
    for (i, job) in list.into_iter().enumerate() {
        if i == 0 {
            kept.push(job.1);
            continue;
        }
        println!("job {i} {}", job.1 .0);
    }
    println!("end");
}
