//! A `task_local!` of a `RefCell`, as a server keeps the time of each stage of a request. What it holds is
//! not reached yet, a gap at its uses alone; the key tokio writes inside is no item that lacks a translation.
//@ gap: reading a shared cell that holds a Cell
//@ gap: call to std::RefCell::try_borrow_mut
use std::cell::RefCell;

tokio::task_local! {
    static SPENT: RefCell<Vec<(&'static str, u64)>>;
}

fn record(stage: &'static str, ms: u64) {
    let _ = SPENT.try_with(|cell| {
        if let Ok(mut spent) = cell.try_borrow_mut() {
            spent.push((stage, ms));
        }
    });
}

#[tokio::main]
async fn main() {
    if std::env::args().count() > 100 {
        record("load", 3);
    }
    println!("ran");
}
