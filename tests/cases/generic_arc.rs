//! An `Arc` of a type parameter is copied per type: its holders see one value's writes.
use std::sync::{Arc, Mutex};

struct Slot<T> {
    value: Mutex<Option<T>>,
}

struct Board<T> {
    slots: Vec<Arc<Slot<T>>>,
}

impl<T: Clone> Board<T> {
    fn open(&mut self) -> Arc<Slot<T>> {
        let slot = Arc::new(Slot { value: Mutex::new(None) });
        self.slots.push(Arc::clone(&slot));
        slot
    }

    fn filled(&self) -> usize {
        self.slots.iter().filter(|s| s.value.lock().unwrap().is_some()).count()
    }
}

fn main() {
    let mut board: Board<u64> = Board { slots: Vec::new() };
    let a = board.open();
    let _b = board.open();
    println!("{}", board.filled());
    *a.value.lock().unwrap() = Some(4);
    println!("{} {:?}", board.filled(), *board.slots[0].value.lock().unwrap());
}
