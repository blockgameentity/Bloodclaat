use std::sync::{Mutex, MutexGuard};

fn lock(m: &Mutex<Vec<u32>>) -> MutexGuard<'_, Vec<u32>> { m.lock().unwrap() }

pub fn run() -> String {
    let m = Mutex::new(vec![1, 2]);
    let a = format!("{}", lock(&m).len());
    let b = format!("{} {}", a, m.lock().unwrap().len());
    b
}
