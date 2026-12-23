use std::sync::atomic::{AtomicUsize, Ordering};

struct Tally {
    total: AtomicUsize,
}

struct Batch {
    words: Vec<String>,
}

impl Tally {
    fn add(&self, batch: Batch) {
        self.total.fetch_add(batch.words.len(), Ordering::Relaxed);
    }
}

static TALLY: Tally = Tally { total: AtomicUsize::new(0) };

fn main() {
    let batch = Batch { words: vec!["a".to_string(), "b".to_string()] };
    TALLY.add(batch);
    println!("{}", TALLY.total.load(Ordering::Relaxed));
}
