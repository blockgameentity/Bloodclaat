//! A closure over `Arc`s that the function it is given to keeps.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct Board(Mutex<BTreeMap<String, u32>>);

#[derive(Clone)]
struct Config {
    name: String,
}

fn handle(cfg: &Config, board: &Board, req: &u32) -> u32 {
    let mut held = board.0.lock().unwrap();
    *held.entry(cfg.name.clone()).or_insert(0) += *req;
    held[&cfg.name]
}

fn serve<F>(handle: F) -> u32
where
    F: Fn(&u32) -> u32 + Send + Sync + 'static,
{
    let handle = Arc::new(handle);
    let mut all = Vec::new();
    for n in 1..4u32 {
        let handle = handle.clone();
        all.push(std::thread::spawn(move || handle(&n)));
    }
    all.into_iter().map(|t| t.join().unwrap()).max().unwrap_or(0)
}

pub fn run() -> String {
    let cfg = Arc::new(Config { name: "a".to_owned() });
    let board = Arc::new(Board::default());
    let got = serve(move |req| handle(&cfg, &board, req));
    format!("{got}")
}
