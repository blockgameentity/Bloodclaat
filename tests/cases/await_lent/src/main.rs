// A future that keeps the `&mut` it was made with, awaited where it is made: `stream.next().await`, as a trait's
// default method makes it through a constructor and a function that hands its argument on.
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::thread;
use std::time::Duration;

trait Source {
    type Item;

    fn poll_item(&mut self, cx: &mut Context<'_>) -> Poll<Option<Self::Item>>;

    fn item(&mut self) -> Item<'_, Self>
    where
        Self: Sized,
    {
        checked(Item::new(self))
    }
}

fn checked<F>(future: F) -> F {
    future
}

struct Item<'a, S> {
    source: &'a mut S,
}

impl<'a, S> Item<'a, S> {
    fn new(source: &'a mut S) -> Self {
        Self { source }
    }
}

impl<S: Source> Future for Item<'_, S> {
    type Output = Option<S::Item>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        self.source.poll_item(cx)
    }
}

#[derive(Default)]
struct Shared {
    ready: Vec<u32>,
    over: bool,
    waker: Option<Waker>,
}

struct Pipe {
    shared: Arc<Mutex<Shared>>,
    given: usize,
}

impl Source for Pipe {
    type Item = u32;

    fn poll_item(&mut self, cx: &mut Context<'_>) -> Poll<Option<u32>> {
        let mut shared = self.shared.lock().unwrap();
        if self.given < shared.ready.len() {
            self.given += 1;
            return Poll::Ready(Some(shared.ready[self.given - 1]));
        }
        if shared.over {
            return Poll::Ready(None);
        }
        shared.waker = Some(cx.waker().clone());
        Poll::Pending
    }
}

struct Count {
    left: u32,
}

impl Source for Count {
    type Item = String;

    fn poll_item(&mut self, _cx: &mut Context<'_>) -> Poll<Option<String>> {
        if self.left == 0 {
            return Poll::Ready(None);
        }
        self.left -= 1;
        Poll::Ready(Some(format!("{} left", self.left)))
    }
}

struct Owner {
    pipe: Pipe,
    sum: u32,
}

impl Owner {
    async fn add(&mut self) -> bool {
        match self.pipe.item().await {
            Some(n) => {
                self.sum += n;
                true
            }
            None => false,
        }
    }
}

struct Put<'a> {
    into: &'a mut Vec<u32>,
    value: Option<u32>,
}

impl Future for Put<'_> {
    type Output = usize;

    fn poll(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<usize> {
        if let Some(value) = self.value.take() {
            self.into.push(value);
        }
        Poll::Ready(self.into.len())
    }
}

fn put_some(into: &mut Vec<u32>, value: Option<u32>) -> Put<'_> {
    Put { value, into }
}

async fn run() {
    let mut count = Count { left: 3 };
    while let Some(text) = count.item().await {
        println!("{text}");
    }
    println!("left {}", count.left);

    let shared = Arc::new(Mutex::new(Shared::default()));
    let writer = {
        let shared = shared.clone();
        thread::spawn(move || {
            for n in 1..=4 {
                thread::sleep(Duration::from_millis(5));
                let waker = {
                    let mut shared = shared.lock().unwrap();
                    shared.ready.push(n);
                    shared.over = n == 4;
                    shared.waker.take()
                };
                if let Some(waker) = waker {
                    waker.wake();
                }
            }
        })
    };
    let mut owner = Owner { pipe: Pipe { shared, given: 0 }, sum: 0 };
    while owner.add().await {}
    writer.join().unwrap();
    println!("sum {}", owner.sum);

    let mut list = vec![7];
    println!("{}", put_some(&mut list, Some(8)).await);
    println!("{}", put_some(&mut list, None).await);
    println!("{list:?}");
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    run().await;
}
