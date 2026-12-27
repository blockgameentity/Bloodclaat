//@ gaps-in: aws-smithy-async
//@ gaps-in: futures-util
//@ gaps-in: futures-core
//@ gaps-in: futures-task
//@ gaps-in: slab
// aws-smithy-async's NowOrLater, a value or a boxed `dyn Future`, awaited: async blocks that sleep, a future with a
// `poll` of its own, a list of boxed futures and one kept in a field.
use aws_smithy_async::future::now_or_later::{NowOrLater, OnlyReady};
use aws_smithy_async::rt::sleep::Sleep;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

#[derive(Debug)]
struct Lookup<'a>(NowOrLater<Result<Vec<u8>, String>, BoxFuture<'a, Result<Vec<u8>, String>>>);

impl<'a> Lookup<'a> {
    fn new(future: impl Future<Output = Result<Vec<u8>, String>> + Send + 'a) -> Self {
        Lookup(NowOrLater::new(Box::pin(future)))
    }
    fn ready(answer: Result<Vec<u8>, String>) -> Self {
        Lookup(NowOrLater::ready(answer))
    }
}

impl Future for Lookup<'_> {
    type Output = Result<Vec<u8>, String>;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        Pin::new(&mut self.0).poll(cx)
    }
}

struct Yields(u32);

impl Future for Yields {
    type Output = Result<Vec<u8>, String>;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.0 == 0 {
            return Poll::Ready(Err("gave way".to_string()));
        }
        self.0 -= 1;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

fn resolve(name: &str) -> Lookup<'_> {
    match name {
        "localhost" => Lookup::ready(Ok(vec![127, 0, 0, 1])),
        "yields" => Lookup::new(Yields(3)),
        _ => {
            let name = name.to_string();
            Lookup::new(async move {
                println!("asking for {name}");
                tokio::time::sleep(Duration::from_millis(5)).await;
                if name.starts_with('x') { Err(format!("no {name}")) } else { Ok(name.into_bytes()) }
            })
        }
    }
}

struct Job {
    name: String,
    run: BoxFuture<'static, u32>,
}

// As its Sleep, and a future that waits for another of its kind.
async fn paused(ms: u64) -> u64 {
    let nap = Sleep::new(async move { tokio::time::sleep(Duration::from_millis(ms)).await });
    println!("{nap:?}");
    nap.await;
    ms
}

#[tokio::main]
async fn main() {
    for name in ["localhost", "yields", "ab", "xy"] {
        println!("{:?}", resolve(name).await);
    }
    println!("{:?}", resolve("later"));
    println!("{}", NowOrLater::<u32, OnlyReady>::ready(5).await);

    println!("{}", paused(2).await);
    let chained = Lookup::new(async { resolve("cd").await.map(|b| b.into_iter().rev().collect()) });
    println!("{:?}", chained.await);

    let mut jobs: Vec<Job> = Vec::new();
    for n in 1..4u32 {
        let run = Box::pin(async move {
            tokio::time::sleep(Duration::from_millis(1)).await;
            println!("job {n}");
            n * n
        });
        jobs.push(Job { name: format!("job{n}"), run });
    }
    println!("made {}", jobs.len());
    let mut sum = 0;
    for job in jobs {
        let got = job.run.await;
        println!("{} {}", job.name, got);
        sum += got;
    }
    println!("{sum}");
}
