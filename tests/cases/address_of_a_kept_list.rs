// The address of a list's elements that a value kept in memory owns: a struct C sees, one behind a lock, a field of one lent.
use std::ffi::c_void;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};
#[repr(C)]
struct Vtbl {
    ptr: extern "C" fn(*mut Blob) -> *mut c_void,
    size: extern "C" fn(*mut Blob) -> usize,
}
#[repr(C)]
struct Blob {
    vtbl: &'static Vtbl,
    refs: AtomicU32,
    data: Vec<u8>,
}
static VTBL: Vtbl = Vtbl {
    ptr: blob_ptr,
    size: blob_size,
};
extern "C" fn blob_ptr(this: *mut Blob) -> *mut c_void {
    unsafe { (*this).data.as_ptr().cast_mut().cast() }
}
extern "C" fn blob_size(this: *mut Blob) -> usize {
    unsafe { (*this).data.len() }
}
fn wrap(data: Vec<u8>) -> *mut Blob {
    Box::into_raw(Box::new(Blob {
        vtbl: &VTBL,
        refs: AtomicU32::new(1),
        data,
    }))
}
struct State {
    buffer: Vec<u8>,
    frames: u32,
}
struct Stream {
    state: Mutex<State>,
    floats: Mutex<Vec<f32>>,
}
fn get_buffer(s: &Stream, out: *mut *mut u8) -> i32 {
    let mut state = s.state.lock().unwrap();
    if state.frames == 0 {
        return -1;
    }
    unsafe { *out = state.buffer.as_mut_ptr() };
    0
}
fn get_floats(s: &Stream, out: *mut *mut f32) {
    unsafe { *out = s.floats.lock().unwrap().as_mut_ptr() };
}
fn main() {
    let b = wrap(vec![1, 2, 3]);
    unsafe {
        let p = ((*b).vtbl.ptr)(b).cast::<u8>();
        *p.add(1) = 9;
        println!(
            "{} {:?} {}",
            ((*b).vtbl.size)(b),
            (*b).data,
            (*b).refs.load(Ordering::Relaxed)
        );
        println!("{}", p == ((*b).vtbl.ptr)(b).cast());
        drop(Box::from_raw(b));
    }
    let s = Stream {
        state: Mutex::new(State {
            buffer: vec![0; 4],
            frames: 1,
        }),
        floats: Mutex::new(vec![0.0; 2]),
    };
    let mut at = [std::ptr::null_mut(); 1];
    println!("{}", get_buffer(&s, at.as_mut_ptr()));
    // The slots move as there are more of them, what a list holds does not.
    let more: Vec<Stream> = (1..100)
        .map(|n| Stream {
            state: Mutex::new(State {
                buffer: vec![n; 4],
                frames: 1,
            }),
            floats: Mutex::new(vec![0.0; 2]),
        })
        .collect();
    unsafe { *at[0].add(2) = 7 };
    println!("{:?}", s.state.lock().unwrap().buffer);
    let mut f = [std::ptr::null_mut(); 1];
    get_floats(&s, f.as_mut_ptr());
    unsafe { *f[0].add(1) = 1.5 };
    println!("{:?}", s.floats.lock().unwrap());
    println!("{:?}", more[98].state.lock().unwrap().buffer);
}
