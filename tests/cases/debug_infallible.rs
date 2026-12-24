//! A derived Debug over `Infallible`, which no value of is ever made.
use std::convert::Infallible;

#[derive(Debug)]
struct Held {
    result: Result<u32, Infallible>,
    never: Option<Infallible>,
}

fn shown<E: std::fmt::Debug>(r: Result<u32, E>) -> String {
    format!("{r:?}")
}

fn main() {
    let held = Held { result: Ok(7), never: None };
    println!("{held:?} {:?}", Request::Destroy);
    let r: Result<u32, Infallible> = Ok(3);
    println!("{r:?} {}", shown(r));
    let unit: Result<u32, ()> = Err(());
    println!("{}", shown(unit));
}

/// As wayland-scanner writes a request enum: a variant that holds one.
#[derive(Debug)]
enum Request {
    Destroy,
    #[allow(dead_code)]
    Never { never: Infallible },
}
