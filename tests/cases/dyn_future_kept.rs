// A boxed `dyn Future` kept in a field beside a value that is there at once, as aws_smithy_async's NowOrLater:
// an async block, a future whose poll is written by hand, and one that is boxed already.
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

struct NowOrLater<T, F> {
    inner: Inner<T, F>,
}

struct Projection<'a, T, F> {
    inner: Pin<&'a mut Inner<T, F>>,
}

impl<T, F> NowOrLater<T, F> {
    fn project(self: Pin<&mut Self>) -> Projection<'_, T, F> {
        unsafe {
            let Self { inner } = self.get_unchecked_mut();
            Projection { inner: Pin::new_unchecked(inner) }
        }
    }
}

enum Inner<T, F> {
    Now { value: Option<T> },
    Later { future: F },
}

enum InnerProj<'a, T, F> {
    Now { value: &'a mut Option<T> },
    Later { future: Pin<&'a mut F> },
}

impl<T, F> Inner<T, F> {
    fn project(self: Pin<&mut Self>) -> InnerProj<'_, T, F> {
        unsafe {
            match self.get_unchecked_mut() {
                Self::Now { value } => InnerProj::Now { value },
                Self::Later { future } => InnerProj::Later { future: Pin::new_unchecked(future) },
            }
        }
    }
}

impl<T: std::fmt::Debug, F> std::fmt::Debug for NowOrLater<T, F> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.inner {
            Inner::Now { value } => f.debug_struct("Now").field("value", value).finish(),
            Inner::Later { .. } => f.debug_struct("Later").field("future", &"<future>").finish(),
        }
    }
}

impl<T, F> NowOrLater<T, F> {
    fn new(future: F) -> Self {
        Self { inner: Inner::Later { future } }
    }
    fn ready(value: T) -> NowOrLater<T, F> {
        Self { inner: Inner::Now { value: Some(value) } }
    }
}

impl<T, F> Future for NowOrLater<T, F>
where
    F: Future<Output = T>,
{
    type Output = T;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> {
        match self.project().inner.project() {
            InnerProj::Now { value } => Poll::Ready(value.take().expect("cannot be called twice")),
            InnerProj::Later { future } => future.poll(cx),
        }
    }
}

type Answer = Result<String, u32>;

#[derive(Debug)]
struct Provide<'a>(NowOrLater<Answer, BoxFuture<'a, Answer>>);

impl<'a> Provide<'a> {
    fn new(future: impl Future<Output = Answer> + Send + 'a) -> Self {
        Provide(NowOrLater::new(Box::pin(future)))
    }
    fn new_boxed(future: Pin<Box<dyn Future<Output = Answer> + Send + 'a>>) -> Self {
        Provide(NowOrLater::new(future))
    }
    fn ready(answer: Answer) -> Self {
        Provide(NowOrLater::ready(answer))
    }
}

impl Future for Provide<'_> {
    type Output = Answer;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Answer> {
        Pin::new(&mut self.0).poll(cx)
    }
}

// Pending once for each step, which wakes itself.
struct Countdown {
    left: u32,
    name: String,
}

impl Future for Countdown {
    type Output = Answer;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Answer> {
        if self.left == 0 {
            return Poll::Ready(Ok(format!("{} is down", self.name)));
        }
        println!("{} {}", self.name, self.left);
        self.left -= 1;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

impl Drop for Countdown {
    fn drop(&mut self) {
        println!("drop {}", self.name);
    }
}

trait Store {
    fn get<'a>(&'a self, key: u32) -> Provide<'a>;
}

struct Fixed(Vec<String>);
struct Slow(String);

impl Store for Fixed {
    fn get<'a>(&'a self, key: u32) -> Provide<'a> {
        Provide::ready(self.0.get(key as usize).cloned().ok_or(key))
    }
}

impl Store for Slow {
    fn get<'a>(&'a self, key: u32) -> Provide<'a> {
        let name = self.0.clone();
        Provide::new(async move {
            println!("asked for {key}");
            if key > 3 { Err(key) } else { Ok(format!("{name}{key}")) }
        })
    }
}

struct Quiet;

impl Wake for Quiet {
    fn wake(self: Arc<Self>) {}
}

fn ask(mut p: Provide<'_>) -> (u32, Answer) {
    let waker = Waker::from(Arc::new(Quiet));
    let mut cx = Context::from_waker(&waker);
    let mut asked = 0;
    loop {
        asked += 1;
        if let Poll::Ready(answer) = Pin::new(&mut p).poll(&mut cx) {
            return (asked, answer);
        }
    }
}

fn main() {
    println!("{:?}", Provide::ready(Ok("now".to_string())));
    println!("{:?}", ask(Provide::ready(Err(7))));
    let stores: Vec<Box<dyn Store>> = vec![Box::new(Fixed(vec!["zero".to_string()])), Box::new(Slow("slow".to_string()))];
    for s in &stores {
        for key in [0, 5] {
            println!("{:?}", ask(s.get(key)));
        }
    }
    let later = Provide::new(Countdown { left: 2, name: "first".to_string() });
    println!("{later:?}");
    println!("{:?}", ask(later));
    println!("{:?}", ask(Provide::new_boxed(Box::pin(Countdown { left: 1, name: "second".to_string() }))));
    let boxed: BoxFuture<'static, Answer> = Box::pin(async { Ok("boxed".to_string()) });
    println!("{:?}", ask(Provide::new_boxed(boxed)));
    let held = Countdown { left: 7, name: "fourth".to_string() };
    let block = Provide::new(async move {
        println!("asked with {}", held.left);
        Ok(held.name.clone())
    });
    println!("{:?}", ask(block));
    // Never asked: only what it holds ends.
    let held = Countdown { left: 8, name: "fifth".to_string() };
    drop(Provide::new(async move {
        let all = held;
        Err(all.left)
    }));
    drop(Provide::new(Countdown { left: 9, name: "third".to_string() }));
}
