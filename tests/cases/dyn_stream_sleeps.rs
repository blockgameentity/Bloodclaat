// A stream behind `dyn` that runs a kept block for each item, which may wait: a method of its trait needs effects
// for one of the types it is given for, and leaves the trait.
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
use std::time::Duration;

trait Stream {
    type Item;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>>;
}

type BoxStream<T> = Pin<Box<dyn Stream<Item = T> + Send>>;

struct Made<F, Fut> {
    make: F,
    now: Option<Pin<Box<Fut>>>,
    left: u32,
}

impl<F, Fut> Unpin for Made<F, Fut> {}

impl<T, F, Fut> Stream for Made<F, Fut>
where
    F: FnMut(u32) -> Fut,
    Fut: Future<Output = T>,
{
    type Item = T;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<T>> {
        if self.now.is_none() {
            if self.left == 0 {
                return Poll::Ready(None);
            }
            self.left -= 1;
            let left = self.left;
            let made = (self.make)(left);
            self.now = Some(Box::pin(made));
        }
        match self.now.as_mut().unwrap().as_mut().poll(cx) {
            Poll::Ready(value) => {
                self.now = None;
                Poll::Ready(Some(value))
            }
            Poll::Pending => Poll::Pending,
        }
    }
}

struct List(Vec<String>);

impl Stream for List {
    type Item = String;

    fn poll_next(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Option<String>> {
        Poll::Ready(self.0.pop())
    }
}

fn slow(name: &str) -> BoxStream<String> {
    let name = name.to_string();
    Box::pin(Made {
        make: move |n| {
            let name = name.clone();
            async move {
                std::thread::sleep(Duration::from_millis(1));
                format!("{name} {n}")
            }
        },
        now: None,
        left: 3,
    })
}

fn all(mut from: BoxStream<String>) -> Vec<String> {
    let mut cx = Context::from_waker(Waker::noop());
    let mut out = Vec::new();
    while let Poll::Ready(Some(item)) = from.as_mut().poll_next(&mut cx) {
        out.push(item);
    }
    out
}

fn main() {
    println!("{:?}", all(slow("slow")));
    println!("{:?}", all(Box::pin(List(vec!["b".to_string(), "a".to_string()]))));
}
