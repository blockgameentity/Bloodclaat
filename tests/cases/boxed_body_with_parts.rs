// A boxed `dyn` of a trait with associated types and its impl of that same trait, as http-body's `BoxBody<D, E>`.
//@ gap: poll_data on a dyn that is not translated
//@ gap: is_end_stream on a dyn that is not translated
//@ gap: a trait with parameters
//@ gap: blanket implementation of Body
//@ gap: associated type P_Target_Data
//@ gap: associated type P_Target_Error
//@ gap: closure type parameter
//@ gap: boxed_body_with_parts::MapErr as dyn
use std::fmt;
use std::pin::Pin;

trait Body {
    type Data;
    type Error;
    fn poll_data(self: Pin<&mut Self>) -> Option<Result<Self::Data, Self::Error>>;
    fn is_end_stream(&self) -> bool {
        false
    }
}

impl<P> Body for Pin<P>
where
    P: Unpin + std::ops::DerefMut,
    P::Target: Body,
{
    type Data = <P::Target as Body>::Data;
    type Error = <P::Target as Body>::Error;
    fn poll_data(self: Pin<&mut Self>) -> Option<Result<Self::Data, Self::Error>> {
        Pin::get_mut(self).as_mut().poll_data()
    }
    fn is_end_stream(&self) -> bool {
        self.as_ref().is_end_stream()
    }
}

struct BoxBody<D, E> {
    inner: Pin<Box<dyn Body<Data = D, Error = E> + Send + Sync + 'static>>,
}

impl<D, E> BoxBody<D, E> {
    fn new<B: Body<Data = D, Error = E> + Send + Sync + 'static>(body: B) -> Self {
        Self { inner: Box::pin(body) }
    }
}

impl<D, E> fmt::Debug for BoxBody<D, E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BoxBody").finish()
    }
}

impl<D, E> Body for BoxBody<D, E> {
    type Data = D;
    type Error = E;
    fn poll_data(mut self: Pin<&mut Self>) -> Option<Result<D, E>> {
        self.inner.as_mut().poll_data()
    }
    fn is_end_stream(&self) -> bool {
        self.inner.is_end_stream()
    }
}

struct Full(Option<Vec<u8>>);

impl Body for Full {
    type Data = Vec<u8>;
    type Error = Box<dyn std::error::Error + Send + Sync>;
    fn poll_data(mut self: Pin<&mut Self>) -> Option<Result<Vec<u8>, Self::Error>> {
        self.0.take().map(|d| if d.is_empty() { Err("empty".into()) } else { Ok(d) })
    }
    fn is_end_stream(&self) -> bool {
        self.0.is_none()
    }
}

struct MapErr<B, F> {
    inner: B,
    f: F,
}

impl<B: Body + Unpin, F: FnMut(B::Error) -> E + Unpin, E> Body for MapErr<B, F> {
    type Data = B::Data;
    type Error = E;
    fn poll_data(self: Pin<&mut Self>) -> Option<Result<B::Data, E>> {
        let this = self.get_mut();
        match Pin::new(&mut this.inner).poll_data() {
            Some(Err(e)) => Some(Err((this.f)(e))),
            Some(Ok(d)) => Some(Ok(d)),
            None => None,
        }
    }
    fn is_end_stream(&self) -> bool {
        self.inner.is_end_stream()
    }
}

fn main() {
    for data in [vec![1u8, 2], vec![]] {
        let mut body: BoxBody<Vec<u8>, String> = BoxBody::new(MapErr { inner: Full(Some(data)), f: |e: Box<dyn std::error::Error + Send + Sync>| e.to_string() });
        println!("{body:?} {}", body.is_end_stream());
        println!("{:?}", Pin::new(&mut body).poll_data());
        println!("{:?} {}", Pin::new(&mut body).poll_data(), body.is_end_stream());
    }
}
