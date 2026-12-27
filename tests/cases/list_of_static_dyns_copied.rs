// `to_vec` of the `&'static [&'static dyn Trait]` a function answers, kept in a struct, as rustls keeps the
// certificate compressors it is built with: none, without the features that bring one.
use std::fmt::Debug;

trait Compressor: Debug + Send + Sync {
    fn shrink(&self, input: Vec<u8>) -> Vec<u8>;
}

#[derive(Debug)]
struct Half;

impl Compressor for Half {
    fn shrink(&self, input: Vec<u8>) -> Vec<u8> {
        input.into_iter().step_by(2).collect()
    }
}

fn none() -> &'static [&'static dyn Compressor] {
    &[]
}

struct Config {
    first: Vec<&'static dyn Compressor>,
    second: Vec<&'static dyn Compressor>,
}

fn main() {
    let mut config = Config { first: none().to_vec(), second: none().to_vec() };
    println!("{} {}", config.first.len(), config.second.len());
    config.first.push(&Half);
    config.second.push(&Half);
    for c in config.first.iter().chain(&config.second) {
        println!("{c:?} {:?}", c.shrink(vec![1, 2, 3]));
    }
}
