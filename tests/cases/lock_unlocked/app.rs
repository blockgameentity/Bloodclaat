use parking_lot::{Mutex, MutexGuard};
use std::sync::Arc;

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn other(m: &Mutex<u32>) -> u32 {
    let mut g = m.try_lock().expect("let go");
    *g += 10;
    *g
}

fn take(state: &mut MutexGuard<'_, u32>, m: &Mutex<u32>) -> Noisy {
    **state += 1;
    MutexGuard::unlocked(state, || Noisy(other(m)))
}

fn early(m: &Mutex<u32>, stop: bool) -> Result<u32, u32> {
    let mut g = m.lock();
    let kept = Noisy(20);
    let made = MutexGuard::unlocked(&mut g, || if other(m) > 0 && stop { Err(5u32) } else { Ok(Noisy(6)) })?;
    Ok(*g + made.0 + kept.0)
}

fn main() {
    let m = Arc::new(Mutex::new(1));
    let mut g = m.lock();
    let made = take(&mut g, &m);
    println!("{} {}", *g, made.0);
    println!("{}", m.try_lock().is_none());
    let held = vec![Noisy(7), Noisy(8)];
    let n = MutexGuard::unlocked(&mut g, || held.into_iter().map(|h| h.0).collect::<Vec<u32>>());
    println!("{n:?}");
    MutexGuard::unlocked(&mut g, || println!("{}", other(&m)));
    *g += 1;
    println!("{}", *g);
    drop(g);
    println!("{:?}", early(&m, true));
    println!("{:?}", early(&m, false));
    println!("{}", m.try_lock().is_some());
}
