use std::fmt::Write;
use std::sync::mpsc::{TrySendError, sync_channel};

pub fn run() -> String {
    let mut out = String::new();
    let (tx, rx) = sync_channel::<String>(1);
    writeln!(out, "{:?}", tx.try_send("a".to_string()).is_ok()).unwrap();
    match tx.try_send("b".to_string()) {
        Ok(()) => out.push_str("sent"),
        Err(e) => writeln!(out, "{e} {e:?}").unwrap(),
    }
    match tx.try_send("c".to_string()) {
        Err(TrySendError::Full(back)) => writeln!(out, "full {back}").unwrap(),
        Err(TrySendError::Disconnected(back)) => writeln!(out, "gone {back}").unwrap(),
        Ok(()) => out.push_str("sent"),
    }
    drop(rx);
    match tx.try_send("d".to_string()) {
        Err(TrySendError::Full(back)) => writeln!(out, "full {back}").unwrap(),
        Err(e) => writeln!(out, "{e} {e:?}").unwrap(),
        Ok(()) => out.push_str("sent"),
    }

    // Of no capacity: there is room only while a receiver is waiting.
    let (tx, rx) = sync_channel::<u32>(0);
    match tx.try_send(1) {
        Err(e) => writeln!(out, "{e}").unwrap(),
        Ok(()) => out.push_str("sent"),
    }
    let worker = std::thread::spawn(move || rx.recv().unwrap());
    let mut n = 2;
    while let Err(TrySendError::Full(back)) = tx.try_send(n) {
        n = back;
        std::thread::yield_now();
    }
    writeln!(out, "took {}", worker.join().unwrap()).unwrap();
    out
}

fn main() {
    print!("{}", run());
}
