// Objects a title holds by address: a header with a table and a count, nested first in structs that
// also hold what C cannot, freed as the type they were made as.
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

#[repr(C)]
pub struct Object { functions: *const *const (), bits: u32, refs: AtomicU32 }
unsafe impl Sync for Object {}
#[repr(transparent)]
struct Table<const N: usize>([*const (); N]);
unsafe impl<const N: usize> Sync for Table<N> {}
type This = *const Object;

impl Object {
    const fn new<const N: usize>(table: &'static Table<N>) -> Self {
        Object { functions: table.0.as_ptr(), bits: 0, refs: AtomicU32::new(0) }
    }
}

struct Told(u32);
impl Drop for Told { fn drop(&mut self) { println!("told {} ends", self.0) } }

#[repr(C)]
struct Fence { object: Object, value: AtomicU64, flags: u32, waiters: Mutex<Vec<Told>>, signalled: AtomicU64 }
impl Drop for Fence { fn drop(&mut self) { println!("fence ends at {}", self.value.load(Ordering::Relaxed)) } }

#[repr(C)]
struct Heap { object: Object, kind: u32, names: Vec<String>, last: u32 }

const _: () = assert!(std::mem::offset_of!(Fence, value) == 16);
const _: () = assert!(std::mem::offset_of!(Fence, signalled) == 64);
const _: () = assert!(std::mem::offset_of!(Heap, kind) == 16);

extern "win64" fn add_ref(this: This) -> u32 { unsafe { &*this }.refs.fetch_add(1, Ordering::Relaxed) + 1 }

fn release_boxed<T>(this: This) -> u32 {
    let refs = &unsafe { &*this }.refs;
    match refs.fetch_update(Ordering::AcqRel, Ordering::Acquire, |n| n.checked_sub(1)) {
        Ok(1) => {
            drop(unsafe { Box::from_raw(this.cast_mut().cast::<T>()) });
            0
        }
        Ok(n) => n - 1,
        Err(_) => 0,
    }
}
extern "win64" fn release_fence(this: This) -> u32 { release_boxed::<Fence>(this) }
extern "win64" fn release_heap(this: This) -> u32 { release_boxed::<Heap>(this) }

fn fence<'a>(this: This) -> &'a Fence { unsafe { &*this.cast::<Fence>() } }
extern "win64" fn completed(this: This) -> u64 { fence(this).value.load(Ordering::Acquire) }
extern "win64" fn signal(this: This, value: u64) -> i32 {
    let f = fence(this);
    let mut waiters = f.waiters.lock().unwrap();
    f.value.store(value, Ordering::Release);
    f.signalled.fetch_add(1, Ordering::Relaxed);
    waiters.push(Told(value as u32));
    waiters.len() as i32
}

static FENCE: Table<4> = Table([add_ref as *const (), release_fence as *const (), completed as *const (), signal as *const ()]);
static HEAP: Table<2> = Table([add_ref as *const (), release_heap as *const ()]);

fn hand_out<T>(object: Box<T>, out: *mut This) -> i32 {
    if out.is_null() { return 1; }
    let object: This = Box::into_raw(object).cast();
    add_ref(object);
    unsafe { out.write(object) };
    0
}

unsafe extern "C" { fn calloc(n: usize, size: usize) -> *mut This; }

fn slot(object: This, at: usize) -> *const () { unsafe { *(*object).functions.add(at) } }
type Count = extern "win64" fn(This) -> u32;

fn main() {
    let at = unsafe { calloc(2, 8) };
    let made = Box::new(Fence { object: Object::new(&FENCE), value: AtomicU64::new(3), flags: 9, waiters: Mutex::new(Vec::new()), signalled: AtomicU64::new(0) });
    println!("{}", hand_out(made, at));
    let a: This = unsafe { *at };
        hand_out(Box::new(Heap { object: Object::new(&HEAP), kind: 5, names: vec!["one".to_string()], last: 77 }), unsafe { at.add(1) });
    let b: This = unsafe { *at.add(1) };
    let done = unsafe { std::mem::transmute::<*const (), extern "win64" fn(This) -> u64>(slot(a, 2)) };
    let set = unsafe { std::mem::transmute::<*const (), extern "win64" fn(This, u64) -> i32>(slot(a, 3)) };
    println!("{} {} {}", done(a), set(a, 40), set(a, 41));
    println!("{} {}", unsafe { *a.cast::<u64>().add(2) }, unsafe { *b.cast::<u32>().add(4) });
    println!("{} {}", fence(a).flags, fence(a).signalled.load(Ordering::Relaxed));
    println!("{} {}", unsafe { *a.cast::<u64>().add(8) }, unsafe { *b.cast::<u32>().add(12) });
    let heap = unsafe { &*b.cast::<Heap>() };
    println!("{} {:?} {}", heap.kind, heap.names, heap.object.bits);
    println!("{}", unsafe { std::mem::transmute::<*const (), Count>(slot(a, 0)) }(a));
    let at = a as usize;
    let waits = std::thread::spawn(move || {
        while unsafe { std::ptr::read_volatile((at as *const u64).add(2)) } < 1000 { std::hint::spin_loop() }
        "seen"
    });
    let many: Vec<_> = (0..4u64).map(|n| std::thread::spawn(move || {
        let this = at as This;
        let (up, down, set) = unsafe { (std::mem::transmute::<*const (), Count>(slot(this, 0)), std::mem::transmute::<*const (), Count>(slot(this, 1)), std::mem::transmute::<*const (), extern "win64" fn(This, u64) -> i32>(slot(this, 3))) };
        for k in 0..200 {
            up(this);
            if k % 100 == 0 { set(this, 50 + n); }
            down(this);
        }
    })).collect();
    for one in many { one.join().unwrap(); }
    fence(a).waiters.lock().unwrap().sort_by_key(|t| t.0);
    set(a, 1000);
    println!("{} {}", waits.join().unwrap(), fence(a).signalled.load(Ordering::Relaxed));
    let release = unsafe { std::mem::transmute::<*const (), Count>(slot(a, 1)) };
    println!("{} {}", release(a), release(a));
    println!("{}", unsafe { std::mem::transmute::<*const (), Count>(slot(b, 1)) }(b));
}
