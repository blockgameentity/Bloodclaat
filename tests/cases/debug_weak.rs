//! `{:?}` of a `Weak`, alone, in a list, an `Option` and as a derived field.
use std::sync::{Arc, Mutex, Weak};

#[derive(Debug, Clone)]
struct Data(Weak<Mutex<u32>>);

#[derive(Debug)]
struct Named {
    id: u32,
    maybe: Option<Weak<Mutex<u32>>>,
}

pub fn run() -> String {
    let cell = Arc::new(Mutex::new(1));
    let data = Data(Arc::downgrade(&cell));
    let named = Named { id: 3, maybe: Some(Arc::downgrade(&cell)) };
    let list = vec![data.clone(), data.clone()];
    let weak = Arc::downgrade(&cell);
    format!("{data:?} {named:?} {list:?} {weak:>9?} {}", *cell.lock().unwrap())
}
