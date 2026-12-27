// An async block and a closure kept in a struct for later: polled it runs once, dropped before it ends what it took.
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

macro_rules! ready {
    ($e:expr) => {
        match $e {
            Poll::Ready(t) => t,
            Poll::Pending => return Poll::Pending,
        }
    };
}

struct Once<Fut> {
    future: Option<Fut>,
}

fn once<Fut: Future>(future: Fut) -> Once<Fut> {
    Once { future: Some(future) }
}

struct OnceProjection<'a, Fut> {
    future: Pin<&'a mut Option<Fut>>,
}

impl<Fut> Once<Fut> {
    fn project(self: Pin<&mut Self>) -> OnceProjection<'_, Fut> {
        unsafe {
            let Self { future } = self.get_unchecked_mut();
            OnceProjection { future: Pin::new_unchecked(future) }
        }
    }
}

impl<Fut: Future> Once<Fut> {
    fn poll_one(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Fut::Output>> {
        let mut this = self.project();
        let v = match this.future.as_mut().as_pin_mut() {
            Some(fut) => ready!(fut.poll(cx)),
            None => return Poll::Ready(None),
        };
        this.future.set(None);
        Poll::Ready(Some(v))
    }

    fn poll_unprojected(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Fut::Output>> {
        let this = unsafe { self.get_unchecked_mut() };
        let v = match &mut this.future {
            Some(f) => ready!(unsafe { Pin::new_unchecked(f) }.poll(cx)),
            None => return Poll::Ready(None),
        };
        this.future = None;
        Poll::Ready(Some(v))
    }
}

struct Loud(&'static str);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn say(b: &Loud, a: &Loud) {
    println!("{} {}", b.0, a.0);
}

// A closure of a generic struct, called through its field.
struct Steps<S, F> {
    f: F,
    state: Option<S>,
}

impl<S, T, F: FnMut(S) -> Option<(T, S)>> Steps<S, F> {
    fn next(&mut self) -> Option<T> {
        let s = self.state.take()?;
        match (self.f)(s) {
            Some((t, s)) => {
                self.state = Some(s);
                Some(t)
            }
            None => None,
        }
    }
}

fn steps<S, T, F: FnMut(S) -> Option<(T, S)>>(state: S, f: F) -> Steps<S, F> {
    Steps { f, state: Some(state) }
}

struct Later<F> {
    f: Option<F>,
}

impl<F: FnOnce() -> String> Later<F> {
    fn go(&mut self) -> String {
        match self.f.take() {
            Some(f) => f(),
            None => "nothing".to_string(),
        }
    }
}

fn main() {
    let mut cx = Context::from_waker(Waker::noop());

    let name = "me".to_string();
    let mut o = Box::pin(once(async move {
        println!("runs");
        name
    }));
    println!("made");
    println!("{:?}", o.as_mut().poll_one(&mut cx));
    println!("{:?}", o.as_mut().poll_one(&mut cx));

    let (a, b) = (Loud("a"), Loud("b"));
    let p = Box::pin(once(async move {
        say(&b, &a);
        1
    }));
    println!("not polled");
    drop(p);
    println!("dropped");

    let (a, b) = (Loud("c"), Loud("d"));
    let mut p = Box::pin(once(async move {
        say(&b, &a);
        2
    }));
    println!("{:?}", p.as_mut().poll_unprojected(&mut cx));
    println!("{:?}", p.as_mut().poll_unprojected(&mut cx));

    // It changes what it took.
    let mut list = vec![1, 2];
    let mut q = Box::pin(once(async move {
        list.push(3);
        list.iter().sum::<i32>()
    }));
    println!("{:?}", q.as_mut().poll_one(&mut cx));

    let top = 3u32;
    let mut k = steps(0u32, move |n| if n < top { Some((n * 2, n + 1)) } else { None });
    while let Some(x) = k.next() {
        println!("{x}");
    }

    let word = "word".to_string();
    let mut later = Later { f: Some(move || word) };
    println!("{} {}", later.go(), later.go());

    let (a, b, c) = (Loud("e"), Loud("f"), Loud("g"));
    let f: Box<dyn FnOnce()> = Box::new(move || {
        say(&b, &a);
        let _own = Loud("own");
        drop(c);
    });
    f();
}
