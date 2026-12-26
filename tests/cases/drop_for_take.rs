//! A `for` over the first items of a list by value: what `take` leaves out ends with the loop, after
//! the items the loop did not reach.

struct Loud(u32);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Cand {
    key: u32,
    held: Loud,
}

fn cands(n: u32) -> Vec<Cand> {
    (0..n).map(|k| Cand { key: k, held: Loud(k + 10) }).collect()
}

fn room(n: usize) -> usize {
    println!("room {n}");
    n
}

fn first(all: Vec<Cand>, n: usize, stop: u32) -> Option<Loud> {
    let mut last = None;
    for cand in all.into_iter().take(room(n)) {
        if cand.key == 1 {
            println!("skip {}", cand.key);
            continue;
        }
        if cand.key == stop {
            println!("stop");
            return Some(cand.held);
        }
        println!("keep {}", cand.key);
        last = Some(cand.held);
    }
    println!("end");
    last
}

fn numbered(all: Vec<Cand>, n: usize) -> usize {
    let mut sum = 0;
    for (i, cand) in all.into_iter().take(n).enumerate() {
        let Some(k) = cand.key.checked_sub(1) else { continue };
        if i == 3 { break }
        println!("{i} {k} {}", cand.held.0);
        sum += i;
    }
    println!("after");
    sum
}

fn main() {
    println!("{}", first(cands(4), 3, 9).is_some());
    println!("{}", first(cands(5), 4, 2).is_some());
    println!("{}", first(cands(2), 7, 9).is_some());
    println!("{}", first(cands(2), 0, 9).is_some());
    println!("{}", numbered(cands(6), 5));
    println!("{}", numbered(cands(3), 2));
    println!("{}", numbered(vec![], 2));
}
