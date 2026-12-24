//! A getter that counts a use, called on what a lock guard reaches that the statement itself takes.

use std::sync::{Mutex, MutexGuard};

pub struct List {
    touched: u32,
    stream: Vec<u32>,
}

impl List {
    fn stream_mut(&mut self) -> &mut Vec<u32> {
        self.touched += 1;
        &mut self.stream
    }
}

static LIST: Mutex<List> = Mutex::new(List { touched: 0, stream: Vec::new() });

fn list(there: bool) -> Option<MutexGuard<'static, List>> {
    if there { Some(LIST.lock().unwrap()) } else { None }
}

fn record(there: bool, v: u32) -> Result<(), &'static str> {
    list(there).ok_or("no list")?.stream_mut().push(v);
    // The lock is free again.
    list(there).ok_or("no list")?.stream_mut().push(v + 1);
    Ok(())
}

pub fn run() -> String {
    let a = record(true, 5);
    let b = record(false, 9);
    let l = LIST.lock().unwrap();
    format!("{a:?} {b:?} {} {:?}", l.touched, l.stream)
}
