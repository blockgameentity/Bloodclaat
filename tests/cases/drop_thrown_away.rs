struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn parse(n: u32) -> Result<Noisy, Noisy> {
    if n % 2 == 0 {
        Ok(Noisy(n))
    } else {
        Err(Noisy(n + 100))
    }
}

fn sides() {
    let a = parse(2).ok();
    println!("a {}", a.is_some());
    let b = parse(3).ok();
    println!("b {}", b.is_some());
    let c = parse(4).err();
    println!("c {}", c.is_some());
    let d = parse(5).err();
    println!("d {}", d.is_some());
}

fn sieve() {
    let kept = Some(Noisy(6)).filter(|n| n.0 > 5);
    println!("kept {}", kept.is_some());
    let gone = Some(Noisy(7)).filter(|n| n.0 > 100);
    println!("gone {}", gone.is_some());
    let none: Option<Noisy> = None;
    let left = none.filter(|n| n.0 > 0);
    println!("none {}", left.is_some());
}

fn main() {
    sides();
    println!("-");
    sieve();
    println!("after");
}
