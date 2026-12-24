//! `join!` and `try_join!`: the futures are one task that runs one at a time, in the order written,
//! each until it waits. The first error of `try_join!` drops the others where they wait.

use std::time::Duration;
use tokio::sync::mpsc;
use tokio::time::sleep;
use tokio::{join, try_join};

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

async fn steps(name: &str, every: u64, count: u32) -> u32 {
    let _held = Noisy("steps");
    for i in 0..count {
        println!("{name} {i}");
        sleep(Duration::from_millis(every)).await;
    }
    println!("{name} done");
    count
}

async fn fails(after: u64) -> Result<u32, String> {
    let _held = Noisy("fails");
    sleep(Duration::from_millis(after)).await;
    Err(format!("failed after {after}"))
}

async fn works(name: &str, after: u64) -> Result<u32, String> {
    let _held = Noisy("works");
    println!("{name} starts");
    sleep(Duration::from_millis(after)).await;
    println!("{name} ends");
    Ok(after as u32)
}

async fn sends(tx: mpsc::Sender<u32>) {
    for i in 1..4 {
        tx.send(i).await.unwrap();
        sleep(Duration::from_millis(20)).await;
        println!("sent {i}");
    }
}

async fn holds(shared: &tokio::sync::Mutex<Vec<u32>>, who: u32) {
    println!("{who} asks");
    let mut held = shared.lock().await;
    println!("{who} has it");
    sleep(Duration::from_millis(30)).await;
    held.push(who);
    println!("{who} gives it back");
}

#[tokio::main]
async fn main() {
    let (a, b, c) = join!(steps("a", 40, 3), steps("b", 100, 2), async {
        println!("c at once");
        7
    });
    println!("{a} {b} {c}");

    // One arm hands the other what it waits for.
    let (tx, mut rx) = mpsc::channel::<u32>(1);
    let prefix = String::from("got");
    let (sum, ()) = join!(
        async {
            let mut sum = 0;
            while let Some(v) = rx.recv().await {
                println!("{prefix} {v}");
                sum += v;
            }
            sum
        },
        sends(tx)
    );
    println!("sum {sum}");

    // A lock one holds across its wait is waited for by the other, which lets it run on.
    let shared = tokio::sync::Mutex::new(Vec::new());
    join!(holds(&shared, 1), holds(&shared, 2));
    println!("{:?}", *shared.lock().await);

    let both: Result<(u32, u32), String> = try_join!(works("x", 10), works("y", 40));
    println!("{both:?}");

    let both: Result<(u32, u32), String> = try_join!(works("slow", 400), fails(30));
    println!("{both:?}");

    // A panic in one ends the program as one in main does.
    let (n, ()) = join!(
        async {
            sleep(Duration::from_millis(20)).await;
            let none: Option<u32> = None;
            none.expect("boom")
        },
        async {
            sleep(Duration::from_millis(400)).await;
            println!("not reached");
        }
    );
    println!("{n}");
}
