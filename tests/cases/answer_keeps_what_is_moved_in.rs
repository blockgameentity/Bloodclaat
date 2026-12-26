//! A trait's method that moves a value into an answer of a type the implementer chooses, as `tower`'s `Layer` puts a
//! service in another: the answer may hold on to what the value holds.
pub trait Layer<S> {
    type Service;
    fn layer(&self, inner: S) -> Self::Service;
}

pub trait Call {
    fn call(&self, n: u32) -> String;
}

#[derive(Clone)]
pub struct Named {
    name: String,
}

impl Call for Named {
    fn call(&self, n: u32) -> String {
        format!("{}{n}", self.name)
    }
}

#[derive(Clone)]
pub struct Then<S, F> {
    inner: S,
    f: F,
}

impl<S: Call> Call for Then<S, u32> {
    fn call(&self, n: u32) -> String {
        format!("{}+", self.inner.call(n + self.f))
    }
}

#[derive(Clone)]
pub struct ThenLayer<F> {
    f: F,
}

impl<F: Clone> Layer<Named> for ThenLayer<F> {
    type Service = Then<Named, F>;
    fn layer(&self, inner: Named) -> Self::Service {
        Then { inner, f: self.f.clone() }
    }
}

pub fn wrapped<S, L: Layer<S>>(layer: &L, service: S) -> L::Service {
    layer.layer(service)
}

fn main() {
    let named = Named { name: "n".to_string() };
    let one = wrapped(&ThenLayer { f: 2u32 }, named.clone());
    println!("{}", one.call(1));
    println!("{}", wrapped(&ThenLayer { f: 7u32 }, named).call(5));
}
