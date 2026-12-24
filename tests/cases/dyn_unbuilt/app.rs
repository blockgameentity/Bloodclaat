use base::{lifetime, plain};

fn main() {
    let c = plain(20);
    println!("{} {}", c.name, lifetime(&c));
}
