//! A receiver walked by `for`, `iter` and `try_iter`, and a pool of workers on one channel.
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel::<u64>();
    for i in 0..5 {
        tx.send(i).unwrap();
    }
    let ready: Vec<u64> = rx.try_iter().collect();
    println!("{ready:?} {}", rx.try_iter().count());
    let sender = thread::spawn(move || {
        for i in 5..10 {
            tx.send(i).unwrap();
        }
    });
    let mut sum = 0;
    for i in rx.iter().take(2) {
        sum += i;
    }
    for i in &rx {
        sum += i;
    }
    sender.join().unwrap();
    println!("{sum}");

    let (jobs, queue) = mpsc::channel::<String>();
    let (done, results) = mpsc::channel::<String>();
    let queue = Arc::new(Mutex::new(queue));
    let workers: Vec<_> = (0..3)
        .map(|_| {
            let queue = queue.clone();
            let done = done.clone();
            thread::spawn(move || {
                loop {
                    let job = queue.lock().unwrap().recv();
                    let Ok(job) = job else { break };
                    done.send(job.to_uppercase()).unwrap();
                }
            })
        })
        .collect();
    drop(done);
    for name in ["a", "b", "c", "d", "e"] {
        jobs.send(name.to_string()).unwrap();
    }
    drop(jobs);
    let mut all: Vec<String> = results.iter().collect();
    all.sort();
    for worker in workers {
        worker.join().unwrap();
    }
    println!("{all:?}");

    let (tx, rx) = mpsc::channel::<u64>();
    tx.send(3).unwrap();
    drop(tx);
    for i in rx {
        println!("got {i}");
    }
}
