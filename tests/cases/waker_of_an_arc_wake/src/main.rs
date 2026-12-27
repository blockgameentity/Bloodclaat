// The wakers of `futures-task`: `waker` takes the `Arc` of an `ArcWake`, and `waker_ref` only lends it.
use futures_task::{ArcWake, noop_waker, noop_waker_ref, waker, waker_ref};
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};

/// Gives only what it must: `wake` is this, and then the end of the `Arc`.
struct Count {
    name: &'static str,
    woken: AtomicUsize,
}

impl ArcWake for Count {
    fn wake_by_ref(arc_self: &Arc<Self>) {
        let before = arc_self.woken.fetch_add(1, Ordering::SeqCst);
        println!("{} woken after {before}, held by {}", arc_self.name, Arc::strong_count(arc_self));
    }
}

impl Drop for Count {
    fn drop(&mut self) {
        println!("{} ends after {}", self.name, self.woken.load(Ordering::SeqCst));
    }
}

struct Told(Arc<Mutex<Vec<String>>>);

impl ArcWake for Told {
    fn wake(self: Arc<Self>) {
        self.0.lock().unwrap().push("taken".to_string());
    }
    fn wake_by_ref(arc_self: &Arc<Self>) {
        arc_self.0.lock().unwrap().push("lent".to_string());
    }
}

/// std's trait beside the other.
struct Plain;

impl Wake for Plain {
    fn wake(self: Arc<Self>) {
        println!("plain");
    }
}

struct Thrice {
    left: u32,
    kept: Option<Waker>,
}

impl Future for Thrice {
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<&'static str> {
        if self.left == 0 {
            return Poll::Ready("ready");
        }
        self.left -= 1;
        let same = self.kept.as_ref().is_some_and(|old| old.will_wake(cx.waker()));
        println!("same as before: {same}");
        self.kept = Some(cx.waker().clone());
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

fn main() {
    let count = Arc::new(Count { name: "count", woken: AtomicUsize::new(0) });
    {
        let lent = waker_ref(&count);
        println!("lent, held by {}", Arc::strong_count(&count));
        let mut cx = Context::from_waker(&lent);
        let mut thrice = Thrice { left: 3, kept: None };
        loop {
            if let Poll::Ready(answer) = Pin::new(&mut thrice).poll(&mut cx) {
                println!("{answer}, held by {}", Arc::strong_count(&count));
                break;
            }
        }
    }
    println!("held by {}", Arc::strong_count(&count));

    let own = waker(count.clone());
    println!("own, held by {} {}", Arc::strong_count(&count), own.will_wake(&waker_ref(&count)));
    own.clone().wake();
    own.wake();
    println!("held by {}", Arc::strong_count(&count));

    let told = Arc::new(Mutex::new(Vec::new()));
    let other = Arc::new(Told(told.clone()));
    waker_ref(&other).wake_by_ref();
    waker(other).wake();
    println!("{:?} {}", told.lock().unwrap(), Arc::strong_count(&told));

    let last = waker(Arc::new(Count { name: "last", woken: AtomicUsize::new(0) }));
    let all: Vec<Waker> = vec![last, Waker::from(Arc::new(Plain)), Waker::noop().clone()];
    for waker in all {
        waker.wake();
    }
    noop_waker_ref().wake_by_ref();
    noop_waker().wake();
    drop(count);
    println!("done");
}
