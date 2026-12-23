//! A panic on one of rayon's threads reaches the caller, and the program ends as Rust's does.

use rayon::prelude::*;

fn main() {
    let small: Vec<u64> = (0..1000u64).into_par_iter().map(|n| n * 2).collect();
    println!("{}", small.iter().sum::<u64>());
    let pool = rayon::ThreadPoolBuilder::new().num_threads(4).build().unwrap();
    pool.install(|| {
        (0..1000u64).into_par_iter().for_each(|n| {
            if n == 700 {
                panic!("at {n}");
            }
        })
    });
    println!("not reached");
}
