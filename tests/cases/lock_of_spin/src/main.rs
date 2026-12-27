//@ gaps-in: spin
//! `spin::Mutex` is a lock as std's is, alone and beside an atomic behind an `Arc`, as flume keeps the waker of a task.
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

struct Loud(u32);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Signal {
    name: spin::Mutex<String>,
    fired: AtomicBool,
}

impl Signal {
    fn fire(&self, by: &str) -> usize {
        self.fired.store(true, Ordering::SeqCst);
        self.name.lock().push_str(by);
        self.name.lock().len()
    }
}

fn main() {
    let lock = Arc::new(spin::Mutex::<Vec<u32>>::new(vec![1, 0]));
    let hands: Vec<_> = (0..4)
        .map(|n| {
            let lock = lock.clone();
            std::thread::spawn(move || {
                for _ in 0..100 {
                    lock.lock()[0] += n;
                }
            })
        })
        .collect();
    for hand in hands {
        hand.join().unwrap();
    }
    let mut held = lock.lock();
    held[1] = 7;
    println!("{:?} {}", *held, lock.try_lock().is_none());
    drop(held);
    println!("{}", lock.try_lock().map(|l| l.len()).unwrap_or(0));

    let signal = Arc::new(Signal { name: spin::Mutex::new("a".to_string()), fired: AtomicBool::new(false) });
    let other = signal.clone();
    println!("{}", std::thread::spawn(move || other.fire("bc")).join().unwrap());
    println!("{} {}", *signal.name.lock(), signal.fired.load(Ordering::SeqCst));

    let loud = spin::Mutex::new(Some(Loud(1)));
    *loud.lock() = Some(Loud(2));
    println!("replaced");
    let taken = loud.lock().take();
    println!("taken {}", taken.as_ref().map_or(0, |l| l.0));
    drop(taken);
    let own = spin::Mutex::new(Loud(3)).into_inner();
    println!("own {}", own.0);
}
