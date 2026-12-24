//! A stored closure over `Arc`s of locks keeps them: ending it gives back nothing anyone can see.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct Board(Mutex<BTreeMap<String, u32>>);

struct Server {
    handle: Box<dyn Fn(u32) -> u32>,
}

fn add(board: &Board, req: u32) -> u32 {
    let mut held = board.0.lock().unwrap();
    *held.entry("a".to_owned()).or_insert(0) += req;
    held["a"]
}

fn server(handle: Box<dyn Fn(u32) -> u32>) -> Server {
    Server { handle }
}

fn made() -> (Server, Arc<Board>) {
    let board = Arc::new(Board::default());
    let kept = board.clone();
    (server(Box::new(move |req| add(&kept, req))), board)
}

pub fn run() -> String {
    let (s, board) = made();
    let a = (s.handle)(2);
    let b = (s.handle)(3);
    let c = add(&board, 1);
    format!("{a} {b} {c}")
}
