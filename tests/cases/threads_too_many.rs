//! More threads waiting at once than Blood's pool can run: it ends the program and says so.
//@ blood-panics
use std::sync::mpsc;
use std::thread;

fn main() {
    let n = 3000u64;
    let (first_send, first) = mpsc::channel::<u64>();
    let mut send_to = first_send;
    let mut handles = Vec::new();
    for _ in 0..n {
        let (send, receive) = mpsc::channel::<u64>();
        let out = std::mem::replace(&mut send_to, send);
        handles.push(thread::spawn(move || {
            let got = receive.recv().unwrap();
            out.send(got + 1).unwrap();
        }));
    }
    println!("spawned");
    send_to.send(0).unwrap();
    println!("{}", first.recv().unwrap());
    for h in handles {
        h.join().unwrap();
    }
}
