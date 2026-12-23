use crossbeam_channel::{Receiver, RecvTimeoutError, Sender, TryRecvError, TrySendError, bounded, unbounded};
use std::fmt::Write;
use std::time::Duration;

struct Owner {
    sender: Sender<(u64, String)>,
}

impl Owner {
    fn offer(&self, n: u64, text: String) -> Result<(), String> {
        match self.sender.try_send((n, text)) {
            Ok(()) => Ok(()),
            Err(TrySendError::Full((_, text))) | Err(TrySendError::Disconnected((_, text))) => Err(text),
        }
    }
}

fn drain(rx: &Receiver<(u64, String)>, out: &mut String) {
    while let Ok((n, text)) = rx.recv() {
        write!(out, "{n}={text};").unwrap();
    }
}

pub fn run() -> String {
    let mut out = String::new();
    let (tx, rx) = bounded(2);
    let owner = Owner { sender: tx };
    for i in 0..4u64 {
        let got = owner.offer(i, format!("item{i}"));
        writeln!(out, "{i} {got:?} len={} full={} empty={}", rx.len(), rx.is_full(), rx.is_empty()).unwrap();
    }
    let Owner { sender } = owner;
    drop(sender);
    drain(&rx, &mut out);
    writeln!(out, "len={} empty={}", rx.len(), rx.is_empty()).unwrap();
    match rx.try_recv() {
        Ok(_) => out.push_str("got"),
        Err(TryRecvError::Empty) => out.push_str("empty"),
        Err(e) => writeln!(out, "{e} {e:?}").unwrap(),
    }
    match rx.recv() {
        Ok(_) => out.push_str("got"),
        Err(e) => writeln!(out, "{e} {e:?}").unwrap(),
    }

    let (tx, rx) = unbounded::<String>();
    match rx.try_recv() {
        Ok(_) => out.push_str("got"),
        Err(e) => writeln!(out, "{e} {e:?}").unwrap(),
    }
    match rx.recv_timeout(Duration::from_millis(5)) {
        Ok(_) => out.push_str("got"),
        Err(e) => writeln!(out, "{e} {e:?}").unwrap(),
    }
    let second = rx.clone();
    let worker = {
        let tx = tx.clone();
        std::thread::spawn(move || {
            for i in 0..3 {
                tx.send(format!("w{i}")).unwrap();
            }
        })
    };
    worker.join().unwrap();
    writeln!(out, "queued {}", tx.len()).unwrap();
    writeln!(out, "{} {}", rx.recv().unwrap(), second.recv().unwrap()).unwrap();
    writeln!(out, "{}", second.try_recv().unwrap()).unwrap();
    drop(rx);
    drop(second);
    match tx.send("late".to_string()) {
        Ok(()) => out.push_str("sent"),
        Err(e) => writeln!(out, "{e} {e:?}").unwrap(),
    }
    match tx.try_send("later".to_string()) {
        Ok(()) => out.push_str("sent"),
        Err(e) => writeln!(out, "{e} {e:?}").unwrap(),
    }
    match bounded::<u32>(1) {
        (tx, rx) => {
            tx.try_send(1).unwrap();
            match tx.try_send(2) {
                Ok(()) => out.push_str("sent"),
                Err(e) => writeln!(out, "{e} {e:?}").unwrap(),
            }
            drop(tx);
            for n in rx.iter() {
                writeln!(out, "iter {n}").unwrap();
            }
        }
    }
    match bounded::<u32>(1).1.recv_timeout(Duration::from_millis(1)) {
        Ok(_) => out.push_str("got"),
        Err(RecvTimeoutError::Timeout) => out.push_str("timeout"),
        Err(e) => writeln!(out, "{e} {e:?}").unwrap(),
    }
    out
}

fn main() {
    print!("{}", run());
}
