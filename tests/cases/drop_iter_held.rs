struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn noisy() -> Vec<Noisy> {
    vec![Noisy(1), Noisy(2), Noisy(3), Noisy(4)]
}

fn counted() {
    let mut it = noisy().into_iter().enumerate();
    if let Some((i, x)) = it.next() {
        println!("{} is {}", i, x.0);
    }
    println!("end of counted");
}

fn early(stop: bool) -> u32 {
    let mut it = noisy().into_iter().map(|x| x.0 + 1);
    let a = it.next();
    if stop {
        return a.unwrap_or(0);
    }
    let b = it.next();
    println!("end of early");
    b.unwrap_or(0)
}


fn main() {
    counted();
    println!("--");
    println!("{}", early(true));
    println!("{}", early(false));
}
