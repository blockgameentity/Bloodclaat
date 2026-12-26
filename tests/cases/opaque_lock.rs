// Structs without a layout of their own that C only hands back: with a lock, a list, a box and a `Drop`.
use std::sync::Mutex;
use std::sync::atomic::{AtomicI32, Ordering};
use std::ffi::c_void;

pub struct Dsp { max: u32, active: Mutex<u32> }
#[repr(C)]
pub struct Status { submitted: u32, completed: u32 }
struct Told(String);
impl Drop for Told { fn drop(&mut self) { println!("{} ends", self.0) } }
pub struct Stream { dsp: *mut Dsp, frames: u32, status: Mutex<Vec<Status>>, told: Option<Told> }
struct State { queued: Vec<u32>, told: Vec<String>, commands: u32 }
struct Connection { event: usize, count: AtomicI32, state: Mutex<State> }
impl Drop for Connection { fn drop(&mut self) { println!("connection ends, {} left", self.state.lock().unwrap().queued.len()) } }

pub extern "C" fn connect(max: u32, out: *mut *mut Dsp) -> i32 {
    let dsp = Box::new(Dsp { max, active: Mutex::new(0) });
    unsafe { out.write(Box::into_raw(dsp)) };
    0
}
pub extern "C" fn activate(dsp: *mut Dsp, frames: u32, stream: *mut *mut Stream) -> i32 {
    if dsp.is_null() { return -1; }
    {
        let dsp = unsafe { &*dsp };
        let mut active = dsp.active.lock().unwrap();
        if *active >= dsp.max { return -2; }
        *active += 1;
    }
    let new = Box::new(Stream { dsp, frames, status: Mutex::new(vec![Status { submitted: 0, completed: 0 }]), told: Some(Told(format!("stream of {frames}"))) });
    unsafe { stream.write(Box::into_raw(new)) };
    0
}
pub extern "C" fn submit(stream: *mut Stream) -> u32 {
    let stream = unsafe { &*stream };
    let mut all = stream.status.lock().unwrap();
    all[0].submitted += stream.frames;
    all.push(Status { submitted: 1, completed: 1 });
    all[0].submitted + all[0].completed + all.len() as u32
}
pub extern "C" fn deactivate(stream: *mut Stream) -> i32 {
    let stream = unsafe { Box::from_raw(stream) };
    let dsp = unsafe { &*stream.dsp };
    *dsp.active.lock().unwrap() -= 1;
    0
}
fn lock(c: &Connection) -> std::sync::MutexGuard<'_, State> { c.state.lock().unwrap() }
extern "C" fn enqueue(c: *mut Connection, n: u32) -> u32 {
    let connection = unsafe { &*c };
    let mut state = lock(connection);
    state.queued.push(n);
    state.told.push(format!("command {n}"));
    state.commands += 1;
    connection.count.fetch_add(1, Ordering::Relaxed);
    state.commands
}
unsafe extern "C" { fn calloc(n: usize, size: usize) -> *mut c_void; }

fn main() {
    let out = unsafe { calloc(2, 8) };
    println!("{}", connect(1, out.cast()));
    let dsp = unsafe { *out.cast::<*mut Dsp>() };
    println!("{} {}", activate(dsp, 512, unsafe { out.cast::<*mut Stream>().add(1) }), activate(dsp, 5, out.cast()));
    let stream = unsafe { *out.cast::<*mut Stream>().add(1) };
    println!("{} {}", submit(stream), submit(stream));
    println!("{}", deactivate(stream));
    let n = *unsafe { &*dsp }.active.lock().unwrap();
    println!("{n}");
    drop(unsafe { Box::from_raw(dsp) });
    let c = Box::into_raw(Box::new(Connection { event: 7, count: AtomicI32::new(0), state: Mutex::new(State { queued: vec![1], told: Vec::new(), commands: 0 }) }));
    let at = c as usize;
    let all: Vec<_> = (0..4).map(|n| std::thread::spawn(move || for k in 0..50 { enqueue(at as *mut Connection, n * 100 + k); })).collect();
    for one in all { one.join().unwrap(); }
    let left = lock(unsafe { &*c });
    println!("{}", left.queued.len());
    drop(left);
    println!("{} {}", unsafe { &*c }.count.load(Ordering::Relaxed), unsafe { (*c).event });
    drop(unsafe { Box::from_raw(c) });
}
