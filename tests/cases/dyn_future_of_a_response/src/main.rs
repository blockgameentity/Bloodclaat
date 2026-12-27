//! A boxed `dyn Future<Output = Result<Response<T>, E>>` in a struct, as hyper-util's `ResponseFuture`: the document names
//! the response by `http::response::Response` and the bodies by `http::Response`, which is one type and one `dyn`.
use http::{Request, Response, StatusCode};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

#[derive(Debug)]
pub struct Refused(u16);

pub struct ResponseFuture {
    inner: Pin<Box<dyn Future<Output = Result<Response<String>, Refused>> + Send>>,
}

impl ResponseFuture {
    fn new<F>(value: F) -> Self
    where
        F: Future<Output = Result<Response<String>, Refused>> + Send + 'static,
    {
        Self { inner: Box::pin(value) }
    }
}

impl Future for ResponseFuture {
    type Output = Result<Response<String>, Refused>;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        self.inner.as_mut().poll(cx)
    }
}

/// Answers once it has been asked `left` times.
struct Answer {
    left: u32,
    of: Option<Request<String>>,
}

impl Future for Answer {
    type Output = Result<Response<String>, Refused>;
    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.left > 0 {
            self.left -= 1;
            cx.waker().wake_by_ref();
            return Poll::Pending;
        }
        let request = self.of.take().unwrap();
        if request.body().is_empty() {
            return Poll::Ready(Err(Refused(400)));
        }
        let text = format!("{} {}", request.uri().path(), request.body());
        Poll::Ready(Ok(Response::builder().status(StatusCode::CREATED).body(text).unwrap()))
    }
}

struct Quiet;

impl Wake for Quiet {
    fn wake(self: Arc<Self>) {}
}

fn run(body: &str, left: u32) {
    let request = Request::builder().uri("/items/7").body(body.to_string()).unwrap();
    let mut future = ResponseFuture::new(Answer { left, of: Some(request) });
    let waker = Waker::from(Arc::new(Quiet));
    let mut cx = Context::from_waker(&waker);
    let mut asked = 1;
    loop {
        match Pin::new(&mut future).poll(&mut cx) {
            Poll::Pending => asked += 1,
            Poll::Ready(Ok(response)) => {
                println!("{} {} after {asked}", response.status(), response.body());
                return;
            }
            Poll::Ready(Err(e)) => {
                println!("{e:?} after {asked}");
                return;
            }
        }
    }
}

fn main() {
    run("a cup", 2);
    run("", 0);
}
