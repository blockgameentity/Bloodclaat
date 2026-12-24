//! `recv_timeout`, which its sender wakes: a message there at the deadline is given, one sent while
//! it waits arrives, the last sender's end ends the wait, and otherwise it gives up.

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

pub fn run() -> String {
    let mut out = String::new();
    let (tx, rx) = mpsc::channel::<u32>();
    out += &format!("{:?}\n", rx.recv_timeout(Duration::ZERO));
    tx.send(1).unwrap();
    out += &format!("{:?}\n", rx.recv_timeout(Duration::ZERO));
    let sender = thread::spawn(move || {
        thread::sleep(Duration::from_millis(5));
        tx.send(2).unwrap();
        thread::sleep(Duration::from_millis(5));
    });
    out += &format!("{:?}\n", rx.recv_timeout(Duration::from_secs(30)));
    out += &format!("{:?}\n", rx.recv_timeout(Duration::from_secs(30)));
    sender.join().unwrap();
    let (held, waiting) = mpsc::sync_channel::<u32>(0);
    let handed = thread::spawn(move || held.send(3).is_ok());
    out += &format!("{:?}\n", waiting.recv_timeout(Duration::from_secs(30)));
    out += &format!("{}\n", handed.join().unwrap());
    out
}
