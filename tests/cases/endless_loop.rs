// A `loop` with no way out, which Blood does not type.
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

fn serve(beats: Arc<AtomicU64>) {
    let mut quiet = 0u32;
    loop {
        if quiet > 3 {
            quiet = 0;
            continue;
        }
        quiet += 1;
        beats.fetch_add(1, Ordering::SeqCst);
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

fn never_answers(x: u64) -> u64 {
    let mut n = x;
    'outer: loop {
        for i in 0..4 {
            if i == 2 {
                continue 'outer;
            }
            n = n.wrapping_add(i);
        }
    }
}

pub fn run() -> String {
    let beats = Arc::new(AtomicU64::new(0));
    let theirs = beats.clone();
    std::thread::spawn(move || serve(theirs));
    while beats.load(Ordering::SeqCst) < 5 {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    let asked = if beats.load(Ordering::SeqCst) == 0 { never_answers(1) } else { 7 };
    format!("{asked}")
}
