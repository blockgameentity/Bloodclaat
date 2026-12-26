use std::env;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

fn main() {
    unsafe { env::set_var("BC_KEEP", "kept") };
    let done = Arc::new(AtomicBool::new(false));
    let mut readers = Vec::new();
    for _ in 0..3 {
        let done = done.clone();
        readers.push(thread::spawn(move || {
            let (mut bad, mut last) = (0, false);
            while !last {
                last = done.load(Ordering::SeqCst);
                if env::var("BC_KEEP").as_deref() != Ok("kept") {
                    bad += 1;
                }
                if env::vars().filter(|(k, v)| k == "BC_KEEP" && v == "kept").count() != 1 {
                    bad += 1;
                }
                if let Ok(v) = env::var("BC_MOVES") {
                    if !v.bytes().all(|b| b == v.as_bytes()[0]) {
                        bad += 1;
                    }
                }
            }
            bad
        }));
    }
    let child = {
        let done = done.clone();
        thread::spawn(move || {
            let mut bad = 0;
            for _ in 0..20 {
                let out = Command::new("sh").arg("-c").arg("echo $BC_KEEP $BC_OWN").env("BC_OWN", "mine").output().unwrap();
                if out.stdout != b"kept mine\n" {
                    bad += 1;
                }
            }
            done.store(true, Ordering::SeqCst);
            bad
        })
    };
    let mut round = 0;
    while round < 3000 || !done.load(Ordering::SeqCst) {
        unsafe { env::set_var("BC_MOVES", ["a", "b", "c"][round % 3].repeat(1 + round % 200)) };
        unsafe { env::set_var(format!("BC_MORE_{}", round % 90), "x".repeat(round % 60)) };
        if round % 7 == 0 {
            unsafe { env::remove_var("BC_MOVES") };
            unsafe { env::remove_var(format!("BC_MORE_{}", (round * 5) % 90)) };
        }
        round += 1;
    }
    let bad: i32 = readers.into_iter().map(|r| r.join().unwrap()).sum();
    println!("{} {}", bad, child.join().unwrap());
    println!("{:?}", env::var("BC_KEEP"));
}
