use std::sync::Arc;
use std::thread;

fn run<F>(n: u32, handle: F) -> u32
where
    F: Fn(u32) -> u32 + Send + Sync + 'static,
{
    let handle = Arc::new(handle);
    let mut threads = Vec::new();
    for i in 0..n {
        let handle = handle.clone();
        threads.push(thread::spawn(move || one(i, &*handle)));
    }
    threads.into_iter().map(|t| t.join().unwrap()).sum()
}

fn one<F>(i: u32, handle: &F) -> u32
where
    F: Fn(u32) -> u32,
{
    handle(i)
}

fn main() {
    println!("{}", run(3, |x| x + 1));
    let base = 10;
    println!("{}", run(4, move |x| x * 2 + base));
}
