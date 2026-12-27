//! A lock without a guard in a boxed struct: a C API hands out its address, one call takes it and another lets go.
use parking_lot::lock_api::RawMutex as _;
use std::sync::atomic::{AtomicI32, Ordering};

pub struct Lock {
    mutex: parking_lot::RawMutex,
    held: AtomicI32,
}

#[repr(C)]
pub struct Section {
    lock: *const Lock,
    lock_count: i32,
    recursion_count: i32,
    owning_thread: u64,
}

impl Section {
    fn lock(&self) -> *const Lock {
        self.lock
    }
}

unsafe fn initialize(section: *mut Section) {
    if section.is_null() {
        return;
    }
    let lock = Box::into_raw(Box::new(Lock { mutex: parking_lot::RawMutex::INIT, held: AtomicI32::new(0) })) as *const Lock;
    unsafe {
        (*section).lock = lock;
        (*section).lock_count = -1;
        (*section).recursion_count = 0;
        (*section).owning_thread = 0;
    }
}

unsafe extern "C" fn enter(section: *mut Section, thread: u64) {
    let Some(section) = (unsafe { section.as_mut() }) else {
        return;
    };
    let lock = section.lock();
    if lock.is_null() {
        return;
    }
    let lock = unsafe { &*lock };
    if !(section.recursion_count > 0 && section.owning_thread == thread) {
        unsafe { lock.mutex.lock() };
    }
    section.recursion_count += 1;
    section.owning_thread = thread;
    section.lock_count = section.recursion_count - 1;
    lock.held.store(section.lock_count, Ordering::Relaxed);
}

unsafe extern "C" fn try_enter(section: *mut Section, thread: u64) -> i32 {
    let Some(section) = (unsafe { section.as_mut() }) else {
        return 0;
    };
    let lock = section.lock();
    if lock.is_null() {
        return 0;
    }
    let lock = unsafe { &*lock };
    if !(section.recursion_count > 0 && section.owning_thread == thread) {
        if !unsafe { lock.mutex.try_lock() } {
            return 0;
        }
    }
    section.recursion_count += 1;
    section.owning_thread = thread;
    section.lock_count = section.recursion_count - 1;
    1
}

unsafe extern "C" fn leave(section: *mut Section) {
    let Some(section) = (unsafe { section.as_mut() }) else {
        return;
    };
    let lock = section.lock();
    if lock.is_null() || section.recursion_count == 0 {
        return;
    }
    let lock = unsafe { &*lock };
    section.recursion_count -= 1;
    section.lock_count = section.recursion_count - 1;
    if section.recursion_count == 0 {
        section.owning_thread = 0;
        unsafe { lock.mutex.unlock() };
    }
}

pub type Slim = *const Lock;

unsafe fn initialize_slim(lock: *mut Slim) {
    let made = Box::into_raw(Box::new(Lock { mutex: parking_lot::RawMutex::INIT, held: AtomicI32::new(0) })) as Slim;
    unsafe { lock.write(made) };
}

unsafe fn slim(lock: *mut Slim) -> Option<&'static Lock> {
    if lock.is_null() {
        return None;
    }
    unsafe { lock.read().as_ref() }
}

unsafe fn acquire(lock: *mut Slim) {
    if let Some(state) = unsafe { slim(lock) } {
        unsafe { state.mutex.lock() };
        state.held.store(1, Ordering::Relaxed);
    }
}

unsafe fn release(lock: *mut Slim) {
    if let Some(state) = unsafe { slim(lock) } {
        state.held.store(0, Ordering::Relaxed);
        unsafe { state.mutex.unlock() };
    }
}

unsafe fn try_acquire(lock: *mut Slim) -> u8 {
    match unsafe { slim(lock) } {
        Some(state) => {
            if unsafe { state.mutex.try_lock() } {
                state.held.store(1, Ordering::Relaxed);
                1
            } else {
                0
            }
        }
        None => 0,
    }
}

/// Four threads add to one number that only the lock keeps whole.
fn counted(lock: *mut Slim) -> u64 {
    let total = Box::into_raw(Box::new(0u64)) as usize;
    let at = lock as usize;
    let threads: Vec<_> = (0..4)
        .map(|_| {
            std::thread::spawn(move || {
                for _ in 0..500 {
                    unsafe {
                        acquire(at as *mut Slim);
                        let seen = *(total as *const u64);
                        *(total as *mut u64) = seen + 1;
                        release(at as *mut Slim);
                    }
                }
            })
        })
        .collect();
    for t in threads {
        t.join().unwrap();
    }
    unsafe { *Box::from_raw(total as *mut u64) }
}

pub fn run() -> String {
    let mut out = String::new();
    let mut section = Section { lock: std::ptr::null(), lock_count: 7, recursion_count: 7, owning_thread: 7 };
    let at = &raw mut section;
    unsafe {
        enter(at, 1);
        out += &format!("{}\n", (*at).recursion_count);
        initialize(at);
        enter(at, 1);
        enter(at, 1);
        let count = (*at).lock_count;
        out += &format!("{} {} {}\n", count, try_enter(at, 2), try_enter(at, 1));
        leave(at);
        leave(at);
        out += &format!("{} {}\n", try_enter(at, 2), (*at).owning_thread);
        leave(at);
        out += &format!("{} {} {}\n", try_enter(at, 2), (*at).owning_thread, (*at).lock_count);
        leave(at);
        leave(at);
        out += &format!("{} {}\n", (*at).recursion_count, (*at).lock_count);
        initialize(std::ptr::null_mut());
    }
    let at: *mut Slim = Box::into_raw(Box::new(std::ptr::null()));
    unsafe {
        out += &format!("{} {}\n", try_acquire(at), try_acquire(std::ptr::null_mut()));
        initialize_slim(at);
        out += &format!("{} {}\n", try_acquire(at), try_acquire(at));
        release(at);
        out += &format!("{}", try_acquire(at));
        release(at);
    }
    out += &format!(" {}\n", counted(at));
    out
}
