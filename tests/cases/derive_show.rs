//! `Debug` derived over fields that Blood shows only in part.
use std::cell::Cell;
use std::collections::VecDeque;

pub struct Once {
    pub at: Cell<u32>,
}

#[derive(Debug)]
pub struct Unit<S>(pub S);

#[derive(Default)]
pub struct Queue {
    pub waiting: VecDeque<u32>,
}

#[derive(Debug)]
pub struct Info {
    pub bits: Unit<[u8; 2]>,
    pub n: u32,
}


pub fn run() -> String {
    let i = Info { bits: Unit([0, 7]), n: 1 };
    let q = Queue::default();
    let o = Once { at: Cell::new(3) };
    format!("{} {} {} {}", i.n, i.bits.0[1], q.waiting.len(), o.at.get())
}
