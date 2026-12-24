//! The program's own `spawn`, `spawn_blocking` and `await_sync` over the runtime's, as a program
//! with one runtime writes them: what is given to them moves into the task, which ends it.

use std::future::Future;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use tokio::runtime::Handle;
use tokio::task::JoinHandle;

struct Noisy(String);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn spawn<F>(f: F) -> JoinHandle<F::Output>
where
    F: Future + Send + 'static,
    F::Output: Send + 'static,
{
    Handle::current().spawn(f)
}

fn spawn_blocking<F, R>(f: F) -> JoinHandle<R>
where
    F: FnOnce() -> R + Send + 'static,
    R: Send + 'static,
{
    Handle::current().spawn_blocking(f)
}

fn await_sync<F: Future>(f: F) -> F::Output {
    tokio::task::block_in_place(|| Handle::current().block_on(f))
}

async fn length(name: Noisy) -> usize {
    name.0.len()
}

fn read(name: &str, early: bool, seen: &Arc<AtomicU32>) -> Option<usize> {
    let held = Noisy(name.to_string());
    let seen = seen.clone();
    let n = await_sync(async move {
        seen.fetch_add(1, Ordering::SeqCst);
        held.0.len()
    });
    if early {
        return None;
    }
    println!("read {name}");
    Some(n)
}

#[tokio::main]
async fn main() {
    let seen = Arc::new(AtomicU32::new(0));
    let task = Noisy("task".to_string());
    let counted = seen.clone();
    let one = spawn(async move {
        counted.fetch_add(10, Ordering::SeqCst);
        task.0.len()
    });
    println!("{}", one.await.unwrap());
    // The task starts on its own: this waits for nothing, and the task ends what it took.
    let (tx, rx) = tokio::sync::oneshot::channel::<u32>();
    let waiting = Noisy("waiting".to_string());
    let five = spawn(async move {
        let got = rx.await.unwrap();
        println!("got {got} {}", waiting.0);
    });
    println!("spawned");
    tx.send(5).unwrap();
    five.await.unwrap();
    let two = spawn(length(Noisy("future".to_string())));
    println!("{}", two.await.unwrap());
    let block = Noisy("blocking".to_string());
    let three = spawn_blocking(move || block.0.len() + 1);
    println!("{}", three.await.unwrap());
    let direct = Noisy("direct".to_string());
    let four = tokio::task::spawn_blocking(move || direct.0.len() + 2);
    println!("{}", four.await.unwrap());
    println!("{:?} {:?}", read("first", false, &seen), read("second", true, &seen));
    println!("{}", seen.load(Ordering::SeqCst));
    println!("{:?} {:?}", part("third", false), part("fourth", true));
}

fn part(name: &str, stop: bool) -> Option<usize> {
    let held = Noisy(name.to_string());
    let n = await_sync(async move {
        let one = if stop { None } else { Some(1) }?;
        println!("part {}", held.0);
        Some(one + held.0.len())
    });
    println!("ran {name}");
    n
}
