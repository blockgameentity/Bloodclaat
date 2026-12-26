// A record leaked for each thread: in a list, taken back from a free list, kept by a guard and a thread-local.
use std::cell::Cell;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::{Condvar, Mutex};

struct OpCell {
    id: usize,
    op: AtomicU32,
}

static CELLS: Mutex<Vec<&'static OpCell>> = Mutex::new(Vec::new());
static FREE: Mutex<Vec<&'static OpCell>> = Mutex::new(Vec::new());

thread_local! {
    static MINE: Cell<Option<&'static OpCell>> = const { Cell::new(None) };
}

struct Pool {
    queue: Mutex<Vec<u32>>,
    ready: Condvar,
}

struct Guard {
    cell: Option<&'static OpCell>,
    prev: u32,
}

impl Drop for Guard {
    fn drop(&mut self) {
        if let Some(c) = self.cell {
            c.op.store(self.prev, Relaxed);
        }
    }
}

fn register() -> &'static OpCell {
    let cell = FREE.lock().unwrap().pop().unwrap_or_else(|| {
        let id = CELLS.lock().unwrap().len();
        let c: &'static OpCell = Box::leak(Box::new(OpCell { id, op: AtomicU32::new(0) }));
        CELLS.lock().unwrap().push(c);
        c
    });
    MINE.with(|m| m.set(Some(cell)));
    cell
}

fn enter(op: u32) -> Guard {
    let cell = MINE.with(|m| m.get());
    let prev = cell.map_or(0, |c| c.op.swap(op, Relaxed));
    Guard { cell, prev }
}

fn ops() -> Vec<(usize, u32)> {
    CELLS.lock().unwrap().iter().map(|c| (c.id, c.op.load(Relaxed))).collect()
}

fn start() -> &'static Pool {
    let pool: &'static Pool = Box::leak(Box::new(Pool { queue: Mutex::new(Vec::new()), ready: Condvar::new() }));
    std::thread::spawn(move || work(pool));
    pool
}

fn work(pool: &'static Pool) {
    let mut queue = pool.queue.lock().unwrap();
    queue.push(7);
    pool.ready.notify_all();
}

pub fn run() -> String {
    let mine = register();
    let outer = enter(3);
    let seen = ops();
    let inner = enter(4);
    let nested = (ops(), inner.prev);
    drop(inner);
    let after = mine.op.load(Relaxed);
    drop(outer);
    FREE.lock().unwrap().push(mine);
    let again = register();
    again.op.store(9, Relaxed);
    let pool = start();
    let mut queue = pool.queue.lock().unwrap();
    while queue.is_empty() {
        queue = pool.ready.wait(queue).unwrap();
    }
    format!("{seen:?} {nested:?} {after} {:?} {:?}", ops(), *queue)
}
