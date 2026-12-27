// A trait with an associated type behind `dyn`: one enum for each type that is given to it.
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

trait Stream {
    type Item;
    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>>;
    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, None)
    }
}

type BoxStream<T> = Pin<Box<dyn Stream<Item = T> + Send>>;

struct Count(u32);

impl Stream for Count {
    type Item = u32;
    fn poll_next(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Option<u32>> {
        if self.0 == 0 {
            return Poll::Ready(None);
        }
        self.0 -= 1;
        Poll::Ready(Some(self.0))
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.0 as usize, Some(self.0 as usize))
    }
}

struct Words {
    left: Vec<String>,
}

impl Stream for Words {
    type Item = Result<String, std::io::Error>;
    fn poll_next(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        Poll::Ready(self.left.pop().map(Ok))
    }
}

// Generic, as a stream over a list.
struct Iter<T> {
    items: std::vec::IntoIter<T>,
}

impl<T> Unpin for Iter<T> {}

impl<T> Stream for Iter<T> {
    type Item = T;
    fn poll_next(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Option<T>> {
        Poll::Ready(self.items.next())
    }
}

struct Loud(&'static str);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Held {
    _loud: Loud,
    left: u32,
}

impl Stream for Held {
    type Item = u32;
    fn poll_next(mut self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Option<u32>> {
        if self.left == 0 {
            return Poll::Ready(None);
        }
        self.left -= 1;
        Poll::Ready(Some(self.left + 100))
    }
}

struct Body {
    from: BoxStream<u32>,
    name: String,
}

impl Body {
    fn all(&mut self, cx: &mut Context<'_>) -> Vec<u32> {
        let mut out = Vec::new();
        while let Poll::Ready(Some(x)) = self.from.as_mut().poll_next(cx) {
            out.push(x);
        }
        out
    }
}

fn pick(which: u32) -> BoxStream<u32> {
    match which {
        0 => Box::pin(Count(3)),
        1 => Box::pin(Iter { items: vec![7, 8].into_iter() }),
        _ => Box::pin(Held { _loud: Loud("held"), left: 2 }),
    }
}

fn main() {
    let mut cx = Context::from_waker(Waker::noop());
    for which in 0..3 {
        let mut b = Body { from: pick(which), name: format!("b{which}") };
        println!("{} {:?}", b.name, b.from.size_hint());
        println!("{:?}", b.all(&mut cx));
    }
    let mut w: BoxStream<Result<String, std::io::Error>> = Box::pin(Words { left: vec!["a".to_string(), "b".to_string()] });
    loop {
        match w.as_mut().poll_next(&mut cx) {
            Poll::Ready(Some(Ok(s))) => println!("{s}"),
            Poll::Ready(Some(Err(e))) => println!("failed {e}"),
            Poll::Ready(None) => break,
            Poll::Pending => println!("pending"),
        }
    }
    let mut boxed: Vec<Box<dyn Stream<Item = &'static str> + Unpin>> = vec![Box::new(Iter { items: vec!["x", "y"].into_iter() })];
    for s in boxed.iter_mut() {
        while let Poll::Ready(Some(x)) = Pin::new(&mut **s).poll_next(&mut cx) {
            println!("{x}");
        }
    }
}
