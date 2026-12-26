use std::env;
use std::thread;

fn home(name: &str) -> String {
    env::var(name).unwrap_or_else(|_| "none".to_string())
}

fn main() {
    unsafe { env::set_var("BC_THREAD_A", "one=1") };
    unsafe { env::set_var("BC_THREAD_AB", "two") };
    unsafe { env::set_var("BC_THREAD_EMPTY", "") };
    let t = thread::spawn(|| {
        for name in ["BC_THREAD_A", "BC_THREAD_AB", "BC_THREAD", "BC_THREAD_EMPTY", "", "BC_THREAD_A=one"] {
            println!("{name:?} {:?} {:?}", home(name), env::var_os(name).is_some());
        }
    });
    t.join().unwrap();
    unsafe { env::remove_var("BC_THREAD_A") };
    println!("{} {}", home("BC_THREAD_A"), home("BC_THREAD_AB"));
}
