use std::collections::VecDeque;

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn list(from: u32) -> Vec<Noisy> {
    vec![Noisy(from), Noisy(from + 1), Noisy(from + 2), Noisy(from + 3)]
}

fn broke() {
    let _mark = Noisy(19);
    for n in list(10) {
        if n.0 == 11 {
            break;
        }
        println!("saw {}", n.0);
    }
    println!("out");
}

fn returned() -> u32 {
    let _mark = Noisy(29);
    for n in list(20) {
        let _own = Noisy(n.0 + 100);
        if n.0 == 21 {
            return n.0;
        }
    }
    0
}

fn tried(at: u32) -> Option<u32> {
    let mut sum = 0;
    for n in list(30) {
        sum += Some(n.0).filter(|x| *x != at)?;
    }
    Some(sum)
}

fn outer() {
    let mut v = list(40);
    'all: for _ in 0..2 {
        for n in v.drain(..2) {
            println!("in {}", n.0);
            continue 'all;
        }
    }
    println!("kept {}", v.len());
}

fn others() {
    let mut d = VecDeque::new();
    d.push_back(Noisy(50));
    d.push_back(Noisy(51));
    for n in d {
        println!("deque {}", n.0);
        break;
    }
    for n in [Noisy(60), Noisy(61)] {
        println!("array {}", n.0);
        break;
    }
    for (a, b) in vec![(Noisy(70), 1u32), (Noisy(71), 2)].into_iter() {
        println!("pair {} {}", a.0, b);
        break;
    }
    println!("done");
}

fn main() {
    broke();
    println!("-");
    println!("got {}", returned());
    println!("-");
    println!("tried {:?}", tried(31));
    println!("tried {:?}", tried(99));
    println!("-");
    outer();
    println!("-");
    others();
}
