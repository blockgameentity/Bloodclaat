struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn take(n: Noisy) {
    println!("took {}", n.0);
}

fn main() {
    let mut v = vec![Noisy(1), Noisy(2), Noisy(3), Noisy(4)];
    for n in v.drain(1..3) {
        println!("at {}", n.0);
    }
    println!("left {}", v.len());
    for n in v.drain(..) {
        take(n);
    }
    println!("left {}", v.len());
    v.push(Noisy(5));
    for _ in v.drain(..) {
        println!("turn");
    }
    println!("after {}", v.len());
}
