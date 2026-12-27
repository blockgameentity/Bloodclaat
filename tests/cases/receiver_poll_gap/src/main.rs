// A receiver polled where a `Pending` is not handed straight on, or beside something else that may wake the task: it
// would wait where it stands, and nothing else would be heard.
//@ gap: Drained.poll: expression: a `poll` of what may be an async block or a receiver, or beside one
//@ gap: Either.poll: expression: a `poll` of what may be an async block or a receiver, or beside one
//@ gap: Told.poll: expression: a waker kept beside a `poll`
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use tokio::sync::mpsc::Receiver;

pub struct Drained { from: Receiver<u32>, sum: u32 }
impl Future for Drained {
    type Output = u32;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<u32> {
        while let Poll::Ready(Some(n)) = self.from.poll_recv(cx) { self.sum += n; }
        Poll::Ready(self.sum)
    }
}

pub struct Bell { rung: Arc<Mutex<(bool, Option<Waker>)>> }
impl Future for Bell {
    type Output = ();
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let mut state = self.rung.lock().unwrap();
        if state.0 { return Poll::Ready(()); }
        state.1 = Some(cx.waker().clone());
        Poll::Pending
    }
}

/// The bell is asked first, and its `Pending` goes nowhere.
pub struct Either { bell: Bell, from: Receiver<u32> }
impl Future for Either {
    type Output = Option<u32>;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<u32>> {
        if Pin::new(&mut self.bell).poll(cx).is_ready() { return Poll::Ready(None); }
        self.from.poll_recv(cx)
    }
}

pub struct Told { kept: Arc<Mutex<Option<Waker>>>, from: Receiver<u32> }
impl Future for Told {
    type Output = Option<u32>;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<u32>> {
        *self.kept.lock().unwrap() = Some(cx.waker().clone());
        self.from.poll_recv(cx)
    }
}

fn main() {
    println!("nothing runs");
}
