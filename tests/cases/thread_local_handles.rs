// A thread-local that is a shared handle: each thread registers its own table once.
use std::sync::{Arc, Mutex};

static ALL: Mutex<Vec<Arc<Mutex<Vec<u32>>>>> = Mutex::new(Vec::new());

fn new_table() -> Arc<Mutex<Vec<u32>>> {
    let table = Arc::new(Mutex::new(Vec::new()));
    ALL.lock().unwrap().push(table.clone());
    table
}

thread_local! {
    static MINE: Arc<Mutex<Vec<u32>>> = new_table();
}

fn note(n: u32) {
    MINE.with(|t| t.lock().unwrap().push(n));
}

fn main() {
    note(1);
    note(2);
    std::thread::spawn(|| {
        note(3);
        note(4);
    })
    .join()
    .unwrap();
    note(5);
    let kept = MINE.with(|t| t.clone());
    let held: Vec<usize> = ALL.lock().unwrap().iter().map(|t| Arc::strong_count(t)).collect();
    let all: Vec<Vec<u32>> = ALL.lock().unwrap().iter().map(|t| t.lock().unwrap().clone()).collect();
    let mine = kept.lock().unwrap().clone();
    println!("{all:?} {held:?} {mine:?}");
}
