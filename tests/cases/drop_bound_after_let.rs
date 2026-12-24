struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn late(n: u32) {
    let held;
    println!("declared");
    if n > 1 {
        held = Noisy(n);
        println!("held {}", held.0);
    }
    println!("end of late");
}

fn either(n: u32) -> Result<u32, u32> {
    let mut held;
    let other = Noisy(100 + n);
    if n == 0 {
        return Err(other.0);
    }
    match n {
        1 => held = Noisy(1),
        _ => {
            held = Noisy(2);
            held = Noisy(held.0 + 1);
        }
    }
    println!("either {}", held.0);
    Ok(held.0)
}

fn main() {
    late(2);
    late(0);
    for n in 0..3 {
        println!("{:?}", either(n));
    }
}
