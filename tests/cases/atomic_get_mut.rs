// A local taken from an atomic's `get_mut`: what is written to it is in the atomic afterwards.
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

struct Data {
    refs: AtomicUsize,
    name: u64,
}

fn start(data: &mut Data) {
    let refs = data.refs.get_mut();
    assert_eq!(*refs, 0);
    *refs = 1;
}

fn twice(n: &mut usize) {
    *n *= 2;
}

fn more(data: &mut Data) {
    let refs = data.refs.get_mut();
    *refs += 4;
    twice(refs);
    println!("held {refs}");
}

fn main() {
    let mut data = Data { refs: AtomicUsize::new(0), name: 7 };
    start(&mut data);
    println!("{}", data.refs.load(Ordering::SeqCst));
    more(&mut data);
    println!("{} {}", data.refs.load(Ordering::SeqCst), data.name);

    let mut flag = AtomicBool::new(false);
    {
        let set = flag.get_mut();
        *set = !*set;
    }
    println!("{}", flag.load(Ordering::SeqCst));

    let shared = Arc::new(data);
    println!("{}", shared.refs.fetch_add(1, Ordering::SeqCst));
    println!("{}", shared.refs.load(Ordering::SeqCst));
}
