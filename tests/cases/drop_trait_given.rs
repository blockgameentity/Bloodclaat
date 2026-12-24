struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

trait Make {
    fn make(n: u32) -> Self;
}

impl Make for u32 {
    fn make(n: u32) -> u32 {
        n + 1
    }
}

trait Sink {
    fn send<R: Make>(&self, items: Vec<Noisy>) -> R;
}

struct Bin(Vec<u32>);

impl Sink for Bin {
    fn send<R: Make>(&self, items: Vec<Noisy>) -> R {
        println!("got {}", items.len());
        R::make(items.len() as u32 + self.0.len() as u32)
    }
}

fn through<S: Sink>(s: &S) -> u32 {
    let items = vec![Noisy(1), Noisy(2)];
    let n: u32 = s.send(items);
    println!("sent");
    n
}

fn main() {
    let b = Bin(vec![7]);
    println!("{}", through(&b));
}
