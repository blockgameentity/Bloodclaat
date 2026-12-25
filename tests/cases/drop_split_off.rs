//! `split_off` moves a list's tail into a new list: both ends are dropped in Rust's order, whether
//! the tail is kept, handed on or thrown away.

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn list() -> Vec<Noisy> {
    vec![Noisy("a"), Noisy("b"), Noisy("c")]
}

fn count(tail: Vec<Noisy>) -> usize {
    tail.len()
}

fn main() {
    let mut kept = list();
    let tail = kept.split_off(1);
    println!("{} {}", kept.len(), tail.len());
    drop(kept);
    println!("then {}", tail.len());
    let mut handed = list();
    println!("handed {}", count(handed.split_off(2)));
    println!("left {}", handed.len());
    let mut thrown = list();
    thrown.split_off(1);
    println!("thrown {}", thrown.len());
}
