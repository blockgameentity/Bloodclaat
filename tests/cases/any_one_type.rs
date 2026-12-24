// A program in which only one type is ever a `dyn Any`: asking for it still has a way to fail.
use std::any::Any;

fn number(held: &dyn Any) -> u64 {
    match held.downcast_ref::<u64>() {
        Some(n) => *n,
        None => 0,
    }
}

fn main() {
    let held: Vec<Box<dyn Any>> = vec![Box::new(7u64), Box::new(9u64)];
    for one in &held {
        println!("{} {}", number(one.as_ref()), one.is::<u64>());
    }
}
