//! A condition variable made on first use, leaked and found again by an address of the caller's.
use parking_lot::lock_api::RawMutex as _;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::OnceLock;

struct Waiter {
    generation: parking_lot::Mutex<u64>,
    woken: parking_lot::Condvar,
    paired: AtomicUsize,
}

pub struct Lock {
    mutex: parking_lot::RawMutex,
    held: AtomicUsize,
}

fn waiter(cv: *mut u64) -> Option<&'static Waiter> {
    if cv.is_null() {
        return None;
    }
    static MADE: OnceLock<parking_lot::RwLock<HashMap<usize, &'static Waiter>>> = OnceLock::new();
    let table = MADE.get_or_init(|| parking_lot::RwLock::new(HashMap::new()));
    let key = cv as usize;
    if let Some(&w) = table.read().get(&key) {
        return Some(w);
    }
    let mut table = table.write();
    if let Some(&w) = table.get(&key) {
        return Some(w);
    }
    let w: &'static Waiter = Box::leak(Box::new(Waiter { generation: parking_lot::Mutex::new(0), woken: parking_lot::Condvar::new(), paired: AtomicUsize::new(0) }));
    table.insert(key, w);
    Some(w)
}

/// Whether `w` is waited on with a second mutex.
fn pair(w: &Waiter, guard: &parking_lot::MutexGuard<'_, u64>) -> bool {
    let mutex = parking_lot::MutexGuard::mutex(guard) as *const parking_lot::Mutex<u64> as usize;
    if w.paired.load(Ordering::Relaxed) == mutex {
        return false;
    }
    let first = w.paired.swap(mutex, Ordering::Relaxed);
    first != 0 && first != mutex
}

fn wake(cv: *mut u64, all: bool) {
    let Some(w) = waiter(cv) else {
        return;
    };
    {
        let mut generation = w.generation.lock();
        *generation = generation.wrapping_add(1);
    }
    if all {
        w.woken.notify_all();
    } else {
        w.woken.notify_one();
    }
}

fn sleep(cv: *mut u64, lock: *const Lock) -> i32 {
    let Some(w) = waiter(cv) else {
        return 0;
    };
    let Some(state) = (unsafe { lock.as_ref() }) else {
        return 0;
    };
    let mut generation = w.generation.lock();
    let mixed = pair(w, &generation);
    let seen = *generation;
    unsafe { state.mutex.unlock() };
    while *generation == seen {
        w.woken.wait(&mut generation);
    }
    drop(generation);
    unsafe { state.mutex.lock() };
    if mixed { -1 } else { 1 }
}

pub fn run() -> String {
    let mut out = String::new();
    let cv = Box::into_raw(Box::new(0u64));
    let other = Box::into_raw(Box::new(0u64));
    let lock = Box::into_raw(Box::new(Lock { mutex: parking_lot::RawMutex::INIT, held: AtomicUsize::new(0) })) as *const Lock;
    let ready = Box::into_raw(Box::new(0u32));
    let (a, l, r) = (cv as usize, lock as usize, ready as usize);
    let sleeper = std::thread::spawn(move || {
        let lock = unsafe { &*(l as *const Lock) };
        unsafe { lock.mutex.lock() };
        let mut told = 0;
        while unsafe { *(r as *const u32) } == 0 {
            told = sleep(a as *mut u64, l as *const Lock);
        }
        lock.held.store(7, Ordering::Relaxed);
        unsafe { lock.mutex.unlock() };
        told
    });
    // The sleeper has let go of the lock only once it counts as waiting.
    while waiter(cv).unwrap().paired.load(Ordering::Relaxed) == 0 {
        std::thread::yield_now();
    }
    let state = unsafe { &*lock };
    unsafe {
        state.mutex.lock();
        *ready = 1;
        state.mutex.unlock();
    }
    wake(cv, true);
    out += &format!("{} {}\n", sleeper.join().unwrap(), state.held.load(Ordering::Relaxed));
    wake(other, false);
    wake(std::ptr::null_mut(), false);
    out += &format!("{} {}\n", *waiter(cv).unwrap().generation.lock(), *waiter(other).unwrap().generation.lock());
    out += &format!("{} {}\n", std::ptr::eq(waiter(cv).unwrap(), waiter(cv).unwrap()), std::ptr::eq(waiter(cv).unwrap(), waiter(other).unwrap()));
    let w = waiter(other).unwrap();
    let mine = parking_lot::Mutex::new(1u64);
    let own = w.generation.lock();
    let first = pair(w, &own);
    let again = pair(w, &own);
    let same = w.paired.load(Ordering::Relaxed) == &w.generation as *const parking_lot::Mutex<u64> as usize;
    let held = mine.lock();
    let mixed = pair(w, &held);
    out += &format!("{first} {again} {same} {mixed}\n");
    out
}
