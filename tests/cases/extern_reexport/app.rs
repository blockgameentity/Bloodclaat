fn take(bag: wire::bags::Bag) -> u32 {
    let mut it = bag.into_iter();
    let first = it.next();
    match &first {
        Some(n) => n.0,
        None => 0,
    }
}

fn main() {
    println!("= {}", take(wire::filled(5)));
    println!("after");
}
