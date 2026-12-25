//! A vtable method that starts a thread: a C callback cannot provide the layer that keeps the
//! threads, so it is a named gap rather than code Blood rejects.
//@ gap: a C callback that needs the layer com_callback_layer.rt.Threads, which it cannot provide
use std::ffi::c_void;

#[repr(C)]
struct WorkerVtbl {
    run: extern "C" fn(*mut Worker) -> usize,
}

#[repr(C)]
struct Worker {
    vtbl: &'static WorkerVtbl,
    seed: usize,
}

static WORKER_VTBL: WorkerVtbl = WorkerVtbl { run: worker_run };

extern "C" fn worker_run(this: *mut Worker) -> usize {
    let seed = unsafe { (*this).seed };
    std::thread::spawn(move || seed * 2).join().unwrap_or(0)
}

fn wrap_worker(seed: usize) -> *mut c_void {
    Box::into_raw(Box::new(Worker { vtbl: &WORKER_VTBL, seed })).cast()
}

fn main() {
    let object = wrap_worker(21).cast::<Worker>();
    println!("{}", unsafe { ((*object).vtbl.run)(object) });
}
