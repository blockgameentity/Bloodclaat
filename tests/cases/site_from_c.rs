// A leaked struct whose address goes out as a number, into C and into tables, and is read back from it.
use std::sync::atomic::{AtomicPtr, AtomicU64, AtomicUsize, Ordering};
use std::sync::Mutex;

#[derive(Debug)]
pub struct Site { pub name: &'static str, pub target: usize, pub ring: bool }

static CALLS: [AtomicUsize; 4] = [const { AtomicUsize::new(0) }; 4];
static NEXT: AtomicUsize = AtomicUsize::new(0);

fn enter(site: &'static Site) {
    let at = NEXT.fetch_add(1, Ordering::Relaxed) % 4;
    CALLS[at].store(site as *const Site as usize, Ordering::Relaxed);
}

fn recent() -> Vec<&'static str> {
    let mut out = Vec::new();
    for call in &CALLS {
        let at = call.load(Ordering::Relaxed);
        if at == 0 { continue }
        out.push(unsafe { (*(at as *const Site)).name });
    }
    out
}

fn last() -> Option<String> {
    let at = CALLS[0].load(Ordering::Relaxed);
    if at == 0 { return None }
    let site = unsafe { &*(at as *const Site) };
    Some(format!("{} {:#x} {}", site.name, site.target, site.ring))
}

/// A site with a count and texts of its own, given to C as the first argument of a callback.
#[derive(Debug)]
pub struct Missing { pub dll: String, pub symbol: String, pub calls: AtomicU64 }

extern "C" fn unimplemented(site: &'static Missing) -> u64 {
    let n = site.calls.fetch_add(1, Ordering::Relaxed);
    println!("{}!{} {}", site.dll, site.symbol, n);
    n
}

unsafe extern "C" {
    fn pthread_create(thread: *mut u64, attr: *const u8, start: usize, arg: u64) -> i32;
    fn pthread_join(thread: u64, out: *mut u64) -> i32;
}

fn call(site: &'static Missing) -> u64 {
    let handler = unimplemented as extern "C" fn(&'static Missing) -> u64;
    let mut thread = 0;
    let mut out = 0;
    unsafe {
        pthread_create(&mut thread, std::ptr::null(), handler as *const () as usize, site as *const Missing as u64);
        pthread_join(thread, &mut out);
    }
    out
}

/// A waitable object behind a handle.
struct Waitable { state: Mutex<u32>, max: u32 }
static TABLE: [AtomicPtr<Waitable>; 3] = [const { AtomicPtr::new(std::ptr::null_mut()) }; 3];
static USED: AtomicUsize = AtomicUsize::new(0);

fn make(object: Waitable) -> usize {
    let leaked: &'static Waitable = Box::leak(Box::new(object));
    let index = USED.fetch_add(1, Ordering::Relaxed);
    TABLE[index].store((leaked as *const Waitable).cast_mut(), Ordering::Release);
    index
}

fn object(handle: usize) -> Option<&'static Waitable> {
    if handle >= TABLE.len() { return None }
    let ptr = TABLE[handle].load(Ordering::Acquire);
    if ptr.is_null() { None } else { Some(unsafe { &*ptr }) }
}

fn main() {
    for (name, target) in [("a.dll!One", 0x10), ("b.dll!Two", 0x20)] {
        let site: &'static Site = Box::leak(Box::new(Site { name, target, ring: target > 0x10 }));
        enter(site);
        enter(site);
    }
    println!("{:?} {:?}", recent(), last());
    let site: &'static Missing = Box::leak(Box::new(Missing { dll: "probe.dll".into(), symbol: "Gone".to_string(), calls: AtomicU64::new(0) }));
    call(site);
    println!("{}", call(site));
    println!("{}", site.calls.load(Ordering::Relaxed));
    let a = make(Waitable { state: Mutex::new(1), max: 5 });
    let b = make(Waitable { state: Mutex::new(7), max: 9 });
    *object(a).unwrap().state.lock().unwrap() += 1;
    *object(a).unwrap().state.lock().unwrap() += 1;
    println!("{} {} {}", object(a).unwrap().state.lock().unwrap(), object(b).unwrap().state.lock().unwrap(), object(b).unwrap().max);
    println!("{} {}", object(2).is_none(), object(3).is_none());
    let old = TABLE[1].swap(std::ptr::null_mut(), Ordering::AcqRel);
    println!("{} {}", unsafe { (*old).max }, object(1).is_none());
    println!("{}", TABLE[1].compare_exchange(std::ptr::null_mut(), old, Ordering::AcqRel, Ordering::Relaxed).is_ok());
    println!("{}", TABLE[1].compare_exchange(std::ptr::null_mut(), old, Ordering::AcqRel, Ordering::Relaxed) == Err(old));
    println!("{}", object(1).unwrap().max);
}
