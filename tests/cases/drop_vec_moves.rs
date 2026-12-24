struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn main() {
    let mut a = vec![Noisy(1), Noisy(2)];
    let mut b = vec![Noisy(3)];
    a.reserve(4);
    a.append(&mut b);
    b.push(Noisy(4));
    a.shrink_to_fit();
    println!("{} {}", a.len(), b.len());
    println!("{}", a[2].0);
}
