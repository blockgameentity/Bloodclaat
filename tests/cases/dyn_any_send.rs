// `dyn Any + Send`: what a program boxes into it, and the payload type of `catch_unwind`, whose
// downcasts translate though a panic here ends the program.
use std::any::Any;

fn message(of: &(dyn Any + Send)) -> String {
    of.downcast_ref::<&str>()
        .map(|s| (*s).to_owned())
        .or_else(|| of.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "something else".to_string())
}

fn guarded(f: fn() -> u32) -> Result<u32, String> {
    match std::panic::catch_unwind(f) {
        Ok(n) => Ok(n),
        Err(p) => Err(message(p.as_ref())),
    }
}

struct Never;

fn main() {
    let all: Vec<Box<dyn Any + Send>> = vec![Box::new("borrowed"), Box::new("owned".to_string()), Box::new(3u32)];
    for one in &all {
        println!("{}", message(one.as_ref()));
        println!("{} {}", one.is::<u32>(), one.downcast_ref::<Never>().is_some());
    }
    let shared: Box<dyn Any + Send + Sync> = Box::new(9i64);
    match shared.downcast::<i64>() {
        Ok(n) => println!("{n}"),
        Err(_) => println!("not"),
    }
    println!("{:?}", guarded(|| 4));
}
