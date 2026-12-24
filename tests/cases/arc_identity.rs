// `Arc::as_ptr` cast to a number: which `Arc` it is, as a key.
use std::collections::HashSet;
use std::sync::{Arc, Mutex};

struct Book {
    pages: Vec<u32>,
}

fn key(book: &Arc<Mutex<Book>>) -> usize {
    Arc::as_ptr(book) as *const () as usize
}

fn main() {
    let first = Arc::new(Mutex::new(Book { pages: vec![1] }));
    let second = Arc::new(Mutex::new(Book { pages: vec![1] }));
    let again = first.clone();
    let mut seen = HashSet::new();
    for book in [&first, &second, &again] {
        seen.insert(key(book));
    }
    let counter = Arc::new(Mutex::new(3u32));
    let id = Arc::as_ptr(&counter) as u64;
    println!("{} {} {}", seen.len(), key(&first) == key(&again), id != key(&second) as u64);
    println!("{} {}", first.lock().unwrap().pages.len() + second.lock().unwrap().pages.len(), id != 0);
}
