// COM objects of our own: a generic count, release and query for each type, in a table made by a macro.
#![allow(non_snake_case)]
use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
type HRESULT = i32;
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Guid { data1: u32, data2: u16, data3: u16, data4: [u8; 8] }
const fn guid(data1: u32, data2: u16, data3: u16, data4: [u8; 8]) -> Guid { Guid { data1, data2, data3, data4 } }
const IUNKNOWN: Guid = guid(0, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]);
#[repr(C)]
pub struct Vtbl<const N: usize>(pub [*const (); N]);
unsafe impl<const N: usize> Sync for Vtbl<N> {}
pub trait Com: 'static {
    const IIDS: &'static [Guid];

    fn refs(&self) -> &AtomicU32;
}
pub fn this<T>(object: *mut T) -> &'static mut T {
    unsafe { &mut *object }
}
pub fn new<T>(object: T) -> *mut T {
    Box::into_raw(Box::new(object))
}
pub extern "win64" fn add_ref<T: Com>(this: *mut c_void) -> u32 {
    unsafe { (*this.cast::<T>()).refs().fetch_add(1, Ordering::Relaxed) + 1 }
}
pub extern "win64" fn release<T: Com>(this: *mut c_void) -> u32 {
    if this.is_null() {
        return 0;
    }
    let refs = unsafe { (*this.cast::<T>()).refs() };
    let Ok(was) = refs.fetch_update(Ordering::AcqRel, Ordering::Acquire, |n| n.checked_sub(1))
    else {
        return 0;
    };
    let left = was - 1;
    if left == 0 {
        drop(unsafe { Box::from_raw(this.cast::<T>()) });
    }
    left
}
pub extern "win64" fn query_interface<T: Com>(
    this: *mut c_void,
    iid: *const Guid,
    out: *mut *mut c_void,
) -> HRESULT {
    if out.is_null() {
        return -1;
    }
    let known = iid.is_null() || {
        let iid = unsafe { &*iid };
        *iid == IUNKNOWN || T::IIDS.contains(iid)
    };
    if !known {
        unsafe { out.write(std::ptr::null_mut()) };
        return -2;
    }
    unsafe {
        (*this.cast::<T>()).refs().fetch_add(1, Ordering::Relaxed);
        out.write(this);
    }
    0
}
pub fn hand_out<T: Com>(object: *mut T, iid: *const Guid, out: *mut *mut c_void) -> HRESULT {
    query_interface::<T>(object.cast(), iid, out)
}
macro_rules! com_vtbl {
    ($ty:ty; $($method:ident),* $(,)?) => {
        Vtbl([query_interface::<$ty> as *const (), add_ref::<$ty> as *const (), release::<$ty> as *const (), $($method as *const ()),*])
    };
}

struct Player { vtbl: &'static Vtbl<5>, refs: AtomicU32, volume: u32, songs: Mutex<Vec<String>> }
impl Com for Player {
    const IIDS: &'static [Guid] = &[guid(1, 2, 3, [4; 8])];
    fn refs(&self) -> &AtomicU32 { &self.refs }
}
impl Drop for Player { fn drop(&mut self) { println!("player ends with {}", self.songs.lock().unwrap().len()) } }
extern "win64" fn Play(this_: *mut Player, n: u32) -> HRESULT {
    let p = this(this_);
    p.volume += n;
    p.songs.lock().unwrap().push(format!("song {n}"));
    p.volume as i32
}
extern "win64" fn Count(this_: *mut Player) -> HRESULT { this(this_).songs.lock().unwrap().len() as i32 }
static PLAYER: Vtbl<5> = com_vtbl!(Player; Play, Count);

struct Clock { vtbl: &'static Vtbl<4>, refs: AtomicU32, ticks: u64 }
impl Com for Clock {
    const IIDS: &'static [Guid] = &[];
    fn refs(&self) -> &AtomicU32 { &self.refs }
}
extern "win64" fn Tick(this_: *mut Clock) -> HRESULT { let c = this(this_); c.ticks += 1; c.ticks as i32 }
static CLOCK: Vtbl<4> = com_vtbl!(Clock; Tick);

unsafe extern "C" { fn calloc(n: usize, size: usize) -> *mut *mut c_void; }
type One = extern "win64" fn(*mut c_void) -> i32;
type Two = extern "win64" fn(*mut c_void, u32) -> i32;
type Query = extern "win64" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32;
// What a title does: the object's first word is the table.
fn slot(object: *mut c_void, at: usize) -> *const () { unsafe { *(*object.cast::<*const *const ()>()).add(at) } }

fn main() {
    let out = unsafe { calloc(4, 8) };
    let id = Box::into_raw(Box::new(guid(1, 2, 3, [4; 8])));
    println!("{}", hand_out(new(Player { vtbl: &PLAYER, refs: AtomicU32::new(0), volume: 10, songs: Mutex::new(Vec::new()) }), id, out));
    println!("{}", hand_out(new(Clock { vtbl: &CLOCK, refs: AtomicU32::new(0), ticks: 4 }), std::ptr::null(), unsafe { out.add(1) }));
    let (p, c) = unsafe { (*out, *out.add(1)) };
    let play = unsafe { std::mem::transmute::<*const (), Two>(slot(p, 3)) };
    println!("{} {}", play(p, 5), play(p, 6));
    println!("{}", unsafe { std::mem::transmute::<*const (), One>(slot(p, 4)) }(p));
    let tick = unsafe { std::mem::transmute::<*const (), One>(slot(c, 3)) };
    println!("{} {}", tick(c), tick(c));
    let query = unsafe { std::mem::transmute::<*const (), Query>(slot(p, 0)) };
    println!("{} {}", query(p, id, unsafe { out.add(2) }), unsafe { *out.add(2) } == p);
    let other = unsafe { std::mem::transmute::<*const (), Query>(slot(c, 0)) };
    println!("{} {}", other(c, id, unsafe { out.add(3) }), unsafe { *out.add(3) }.is_null());
    for (o, n) in [(p, 3), (c, 1)] {
        let release = unsafe { std::mem::transmute::<*const (), One>(slot(o, 2)) };
        for _ in 1..n { println!("left {}", release(o)); }
    }
    let release = unsafe { std::mem::transmute::<*const (), One>(slot(c, 2)) };
    println!("clock {}", release(c));
}
