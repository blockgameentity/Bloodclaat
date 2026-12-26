// One COM object for every kind of state, as DirectStorage's are: a generic struct in memory.
use std::ffi::c_void;
use std::sync::atomic::{AtomicI32, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

#[repr(C)]
pub struct Instance<T> { pub vtable: *const usize, pub refs: AtomicU32, pub state: T }
impl<T> Instance<T> {
    pub fn create(vtable: &'static [usize], state: T) -> *mut c_void {
        Box::into_raw(Box::new(Instance { vtable: vtable.as_ptr(), refs: AtomicU32::new(1), state })).cast()
    }
}
pub extern "win64" fn query_instance<T>(this: *const Instance<T>, iid: *const u8, out: *mut *mut c_void) -> i32 {
    if out.is_null() { return -1; }
    if iid.is_null() {
        unsafe { out.write(std::ptr::null_mut()) };
        return -2;
    }
    add_ref_instance(this);
    unsafe { out.write(this.cast_mut().cast()) };
    0
}
pub extern "win64" fn add_ref_instance<T>(this: *const Instance<T>) -> u32 { unsafe { &*this }.refs.fetch_add(1, Ordering::Relaxed) + 1 }
pub extern "win64" fn release_instance<T>(this: *mut Instance<T>) -> u32 {
    let left = unsafe { &*this }.refs.fetch_sub(1, Ordering::AcqRel) - 1;
    if left == 0 { drop(unsafe { Box::from_raw(this) }); }
    left
}

pub struct File { pub path: String }
impl Drop for File { fn drop(&mut self) { println!("{} closed", self.path) } }
pub struct StatusArray { pub entries: Box<[AtomicI32]> }
pub struct Queue { pending: Mutex<Vec<(usize, u32)>>, name: String }
type StatusRef = *mut Instance<StatusArray>;
type QueueRef = *mut Instance<Queue>;

extern "win64" fn file_length(this: *mut Instance<File>) -> u32 { unsafe { &*this }.state.path.len() as u32 }
extern "win64" fn status_result(this: StatusRef, index: u32) -> i32 {
    let entries = &unsafe { &*this }.state.entries;
    entries.get(index as usize).map_or(-3, |e| e.load(Ordering::Acquire))
}
extern "win64" fn enqueue(this: QueueRef, array: StatusRef, index: u32) {
    if array.is_null() { return; }
    let entries = &unsafe { &*array }.state.entries;
    if let Some(slot) = entries.get(index as usize) { slot.store(-9, Ordering::Release); }
    add_ref_instance(array);
    unsafe { &*this }.state.pending.lock().unwrap().push((array as usize, index));
}
extern "win64" fn submit(this: QueueRef) -> u32 {
    let queue = &unsafe { &*this }.state;
    let work = std::mem::take(&mut *queue.pending.lock().unwrap());
    println!("{} submits {}", queue.name, work.len());
    let count = work.len() as u32;
    for (array, index) in work {
        let array = array as StatusRef;
        unsafe { &*array }.state.entries[index as usize].store(index as i32, Ordering::Release);
        release_instance(array);
    }
    count
}

fn file_vtable() -> &'static [usize] {
    static VT: OnceLock<&'static [usize]> = OnceLock::new();
    VT.get_or_init(|| Box::leak(vec![query_instance::<File> as usize, add_ref_instance::<File> as usize, release_instance::<File> as usize, file_length as usize].into_boxed_slice()))
}
fn status_vtable() -> &'static [usize] {
    static VT: OnceLock<&'static [usize]> = OnceLock::new();
    VT.get_or_init(|| Box::leak(vec![query_instance::<StatusArray> as usize, add_ref_instance::<StatusArray> as usize, release_instance::<StatusArray> as usize, status_result as usize].into_boxed_slice()))
}
fn queue_vtable() -> &'static [usize] {
    static VT: OnceLock<&'static [usize]> = OnceLock::new();
    VT.get_or_init(|| Box::leak(vec![query_instance::<Queue> as usize, add_ref_instance::<Queue> as usize, release_instance::<Queue> as usize, enqueue as usize, submit as usize].into_boxed_slice()))
}

type One = extern "win64" fn(*mut c_void) -> u32;
fn slot(object: *mut c_void, at: usize) -> usize { unsafe { *(*object.cast::<*const usize>()).add(at) } }

fn main() {
    let file = Instance::create(file_vtable(), File { path: "level.pak".to_string() });
    let status = Instance::create(status_vtable(), StatusArray { entries: (0..4).map(|_| AtomicI32::new(0)).collect() });
    let queue = Instance::create(queue_vtable(), Queue { pending: Mutex::new(Vec::new()), name: "io".to_string() });
    let one = |object: *mut c_void, at: usize| unsafe { std::mem::transmute::<usize, One>(slot(object, at)) }(object);
    println!("{} {}", one(file, 3), one(file, 1));
    let result = unsafe { std::mem::transmute::<usize, extern "win64" fn(*mut c_void, u32) -> i32>(slot(status, 3)) };
    let put = unsafe { std::mem::transmute::<usize, extern "win64" fn(*mut c_void, *mut c_void, u32)>(slot(queue, 3)) };
    put(queue, status, 2);
    put(queue, status, 3);
    put(queue, std::ptr::null_mut(), 1);
    println!("{} {} {}", result(status, 2), result(status, 1), result(status, 7));
    println!("submitted {}", one(queue, 4));
    println!("{} {}", result(status, 2), result(status, 3));
    println!("{} {}", one(file, 2), one(file, 2));
    println!("{} {}", one(status, 2), one(queue, 2));
}
