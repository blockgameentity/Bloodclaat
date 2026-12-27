//! Values boxed for a callback that is given a plain address: a number, a struct taken apart as it is unboxed, a `Result`.
use std::ffi::c_void;
use std::sync::Arc;

type Callback = extern "C" fn(*mut c_void, bool);

struct Task {
    context: *mut c_void,
    work: Callback,
}

struct Call {
    name: String,
}

impl Drop for Call {
    fn drop(&mut self) {
        println!("call {} ended", self.name);
    }
}

fn run(tasks: Vec<Task>, canceled: bool) {
    for t in tasks {
        (t.work)(t.context, canceled);
    }
}

fn schedule(call: &Arc<Call>, block: *mut u32, accepted: bool) -> Option<Task> {
    struct Work {
        call: Arc<Call>,
        block: *mut u32,
    }
    extern "C" fn work(context: *mut c_void, canceled: bool) {
        let Work { call, block } = *unsafe { Box::from_raw(context.cast::<Work>()) };
        if canceled {
            println!("{} canceled", call.name);
            return;
        }
        unsafe { *block += call.name.len() as u32 };
        println!("{} ran, held by {}", call.name, Arc::strong_count(&call));
    }
    let context = Box::into_raw(Box::new(Work { call: Arc::clone(call), block }));
    if !accepted {
        drop(unsafe { Box::from_raw(context) });
        return None;
    }
    Some(Task { context: context.cast(), work })
}

const TOLD: u32 = 4;

fn notify(status: u32, info: usize) {
    if status == TOLD && info != 0 {
        println!("told {}", unsafe { *(info as *const u32) });
    }
    if status == TOLD && info != 0 {
        drop(unsafe { Box::from_raw(info as *mut u32) });
    }
}

fn write(len: u32) {
    let cell = Box::into_raw(Box::new(len)) as usize;
    notify(TOLD, cell);
}

type Provider = extern "C" fn(u32, *mut c_void, *mut u8) -> i32;

fn finished_with(result: Result<Vec<u8>, i32>, out: *mut u8) -> i32 {
    type Data = Result<Vec<u8>, i32>;
    extern "C" fn provider(op: u32, context: *mut c_void, out: *mut u8) -> i32 {
        let result = context.cast::<Data>();
        match op {
            0 => {
                let (hr, len) = match unsafe { &*result } {
                    Ok(bytes) => (0, bytes.len()),
                    Err(hr) => (*hr, 0),
                };
                println!("begun {hr} {len}");
            }
            1 => unsafe {
                if let Ok(bytes) = &*result {
                    out.copy_from(bytes.as_ptr(), bytes.len());
                }
            },
            2 => drop(unsafe { Box::from_raw(result) }),
            _ => return -1,
        }
        0
    }
    let context = Box::into_raw(Box::new(result));
    let told: Provider = provider;
    (0..4).map(|op| told(op, context.cast(), out)).sum()
}

fn main() {
    let call = Arc::new(Call { name: "first".to_string() });
    let mut block = 5u32;
    let at = &raw mut block;
    let tasks: Vec<Task> = [true, false, true].iter().filter_map(|a| schedule(&call, at, *a)).collect();
    println!("{} tasks, held by {}", tasks.len(), Arc::strong_count(&call));
    run(tasks, false);
    run(schedule(&call, at, true).into_iter().collect(), true);
    println!("{} held by {}", unsafe { *at }, Arc::strong_count(&call));
    drop(call);
    write(77);
    notify(TOLD, 0);
    let mut out = [0u8; 4];
    println!("{} {}", finished_with(Ok(vec![1, 2, 3]), out.as_mut_ptr()), finished_with(Err(-7), out.as_mut_ptr()));
    println!("{out:?}");
}
