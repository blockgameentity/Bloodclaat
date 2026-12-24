struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn open(n: u32) -> Result<Noisy, Noisy> {
    if n > 1 {
        Ok(Noisy(n))
    } else {
        Err(Noisy(n + 100))
    }
}

fn read(n: u32) {
    let _first = Noisy(n + 50);
    let held = match open(n) {
        Ok(held) => held,
        Err(_) => return,
    };
    println!("read {}", held.0);
}

fn main() {
    read(1);
    println!("-");
    read(2);
    println!("after");
}
