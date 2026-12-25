//! A method table of copies of a const generic function that reach a static and a list the program
//! made: called through C, they see the program's values.
use std::sync::Mutex;

type Method = extern "C" fn() -> usize;

struct Table<const N: usize>([*const (); N]);
unsafe impl<const N: usize> Sync for Table<N> {}

static CALLS: Mutex<Vec<usize>> = Mutex::new(Vec::new());

extern "C" fn note<const SLOT: usize>() -> usize {
    let mut calls = CALLS.lock().unwrap();
    calls.push(SLOT);
    calls.iter().sum::<usize>() * 10 + calls.len()
}

const fn table<const N: usize>() -> [*const (); N] {
    let all = [note::<3> as *const (), note::<5> as *const ()];
    let mut out = [std::ptr::null(); N];
    let mut i = 0;
    while i < N {
        out[i] = all[i];
        i += 1;
    }
    out
}

static WRITTEN: Table<1> = Table([note::<100> as *const ()]);
static RUN: Table<2> = Table(table::<2>());

fn call(slot: *const ()) -> usize {
    let method: Method = unsafe { std::mem::transmute(slot) };
    method()
}

fn main() {
    CALLS.lock().unwrap().push(1);
    let written = (&raw const WRITTEN).cast::<*const ()>();
    let run = (&raw const RUN).cast::<*const ()>();
    println!("{}", call(unsafe { written.read() }));
    println!("{} {}", call(unsafe { run.read() }), call(unsafe { run.add(1).read() }));
    println!("{:?}", CALLS.lock().unwrap());
}
