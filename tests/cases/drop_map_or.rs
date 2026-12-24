struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn main() {
    let a = Some(Noisy(1)).map_or(0, |n| n.0);
    println!("a {}", a);
    let none: Option<Noisy> = None;
    let b = none.map_or_else(|| 7, |n| n.0);
    println!("b {}", b);
    let c: Result<Noisy, u8> = Ok(Noisy(2));
    println!("c {}", c.map_or(0, |n| n.0));
    let t = std::thread::spawn(|| 5u32);
    println!("t {}", t.join().unwrap());
    println!("end");
}
