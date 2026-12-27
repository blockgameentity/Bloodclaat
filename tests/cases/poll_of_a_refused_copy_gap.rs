// A future of the program over any future beside one over a marker, as aws-smithy-async's NowOrLater, polled by the holder of one with a boxed trait object of the program.
//@ gap: Endpoint.poll: use of poll_of_a_refused_copy_gap.NowOrLater.Future_poll_Result_String_String_Result_String_String, which is not translated
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

pub enum OnlyReady {}
pub enum Inner<T, F> { Now { value: Option<T> }, Later { future: F } }
pub struct NowOrLater<T, F> { inner: Inner<T, F> }
impl<T, F> NowOrLater<T, F> {
    pub fn new(future: F) -> Self { Self { inner: Inner::Later { future } } }
    pub fn ready(value: T) -> Self { Self { inner: Inner::Now { value: Some(value) } } }
}
impl<T: Unpin, F: Future<Output = T> + Unpin> Future for NowOrLater<T, F> {
    type Output = T;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<T> {
        match &mut self.get_mut().inner { Inner::Now { value } => Poll::Ready(value.take().expect("cannot be called twice")), Inner::Later { future } => Pin::new(future).poll(cx) }
    }
}
impl<T: Unpin> Future for NowOrLater<T, OnlyReady> {
    type Output = T;
    fn poll(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<T> {
        match &mut self.get_mut().inner { Inner::Now { value } => Poll::Ready(value.take().expect("cannot be called twice")), Inner::Later { .. } => unreachable!() }
    }
}

// A trait object of the program that is a future by what it asks for.
pub trait Named: Future + Send {}
impl<F: Future + Send> Named for F {}
type Boxed<T> = Pin<Box<dyn Named<Output = T>>>;
pub struct Endpoint(NowOrLater<Result<String, String>, Boxed<Result<String, String>>>);
impl Endpoint {
    pub fn new(f: impl Future<Output = Result<String, String>> + Send + 'static) -> Self { Self(NowOrLater::new(Box::pin(f))) }
    pub fn ready(v: Result<String, String>) -> Self { Self(NowOrLater::ready(v)) }
}
impl Future for Endpoint {
    type Output = Result<String, String>;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> { Pin::new(&mut self.0).poll(cx) }
}

struct Still;
impl Wake for Still { fn wake(self: Arc<Self>) {} }
fn asked<F: Future + Unpin>(mut f: F) -> F::Output {
    let waker = Waker::from(Arc::new(Still));
    match Pin::new(&mut f).poll(&mut Context::from_waker(&waker)) { Poll::Ready(v) => v, Poll::Pending => panic!("pending") }
}

pub fn run() -> String {
    let only: NowOrLater<i32, OnlyReady> = NowOrLater::ready(5);
    format!("{:?} {:?} {}", asked(Endpoint::ready(Ok("now".into()))), asked(Endpoint::new(async { Err("later".to_string()) })), asked(only))
}
