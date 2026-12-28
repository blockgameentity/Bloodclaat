//@ gaps-in: pin-project-lite
//! A future that is run within a guard, awaited where it is made: tracing's `Instrumented`, whose `poll` enters a span
//! and whose drop enters it once more to end the future, and its `WithDispatch`, which has no drop of its own.
use pin_project_lite::pin_project;
use std::future::Future;
use std::mem::ManuallyDrop;
use std::pin::Pin;
use std::task::{Context, Poll};

#[derive(Debug)]
pub struct Span {
    name: String,
}

pub struct Entered<'a> {
    span: &'a Span,
}

impl Span {
    fn new(name: &str) -> Span {
        println!("new {name}");
        Span { name: name.to_string() }
    }
    fn enter(&self) -> Entered<'_> {
        println!("-> {}", self.name);
        Entered { span: self }
    }
}

impl Drop for Entered<'_> {
    fn drop(&mut self) {
        println!("<- {}", self.span.name);
    }
}

impl Drop for Span {
    fn drop(&mut self) {
        println!("-- {}", self.name);
    }
}

pin_project! {
    #[project = InstrumentedProj]
    #[must_use = "futures do nothing unless you `.await` or poll them"]
    pub struct Instrumented<T> {
        #[pin]
        inner: ManuallyDrop<T>,
        span: Span,
    }

    impl<T> PinnedDrop for Instrumented<T> {
        fn drop(this: Pin<&mut Self>) {
            let this = this.project();
            let _enter = this.span.enter();
            unsafe { ManuallyDrop::drop(this.inner.get_unchecked_mut()) }
        }
    }
}

impl<'a, T> InstrumentedProj<'a, T> {
    fn span_and_inner_pin_mut(self) -> (&'a mut Span, Pin<&'a mut T>) {
        let inner = unsafe { self.inner.map_unchecked_mut(|v| &mut **v) };
        (self.span, inner)
    }
}

impl<T: Future> Future for Instrumented<T> {
    type Output = T::Output;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let (span, inner) = self.project().span_and_inner_pin_mut();
        let _enter = span.enter();
        inner.poll(cx)
    }
}

pub trait Instrument: Sized {
    fn instrument(self, span: Span) -> Instrumented<Self> {
        Instrumented { inner: ManuallyDrop::new(self), span }
    }
    fn within(self, span: Span) -> Within<Self> {
        Within { inner: self, span }
    }
}

impl<T: Sized> Instrument for T {}

pin_project! {
    pub struct Within<T> {
        #[pin]
        inner: T,
        span: Span,
    }
}

impl<T: Future> Future for Within<T> {
    type Output = T::Output;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.project();
        let span = this.span;
        let future = this.inner;
        let _enter = span.enter();
        future.poll(cx)
    }
}

struct Loud(u32);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("{} goes", self.0);
    }
}

async fn attempt(list: &mut Vec<u32>, held: Loud, i: u32) -> Result<u32, String> {
    println!("attempt {i} with {}", held.0);
    list.push(i);
    if i % 2 == 0 {
        return Err(format!("{i} is even"));
    }
    Ok(held.0 + i)
}

async fn all(list: &mut Vec<u32>) -> Result<u32, String> {
    let mut sum = 0;
    for i in [1, 3, 4, 5] {
        sum += attempt(list, Loud(i * 10), i).instrument(Span::new("attempt")).await?;
    }
    Ok(sum)
}

fn part(name: &str, i: u32) -> String {
    format!("{name} {i}")
}

async fn joined(first: String, second: String, by: &str) -> String {
    format!("{first}{by}{second}")
}

#[tokio::main]
async fn main() {
    let both = joined(part("one", 1), part("two", 2), ", ").instrument(Span::new("joined")).await;
    println!("{both}");
    let mut list = Vec::new();
    println!("{:?}", all(&mut list).await);
    println!("{list:?}");
    let name = String::from("block");
    let long = async {
        list.push(7);
        println!("in {name}");
        list.len()
    }
    .instrument(Span::new(&name))
    .await;
    println!("{long}");
    let kept = Loud(1);
    let got = async move { kept.0 + 1 }.within(Span::new("within")).await;
    println!("{got}");
    println!("{list:?}");
}
