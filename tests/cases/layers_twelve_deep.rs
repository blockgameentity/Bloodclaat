//! Twelve layers, each in a `Stack` around the last, as a `ServiceBuilder` of `tower` makes them: what each makes is said
//! by what the one inside it makes. Looked up anew at every depth, that takes longer with each layer than twice the last.
pub trait Service {
    fn call(&mut self, n: u64) -> u64;
}

pub trait Layer<S> {
    type Service;
    fn layer(&self, inner: S) -> Self::Service;
}

pub struct Base;

impl Service for Base {
    fn call(&mut self, n: u64) -> u64 {
        n
    }
}

pub struct Add<S>(S, u64);

impl<S: Service> Service for Add<S> {
    fn call(&mut self, n: u64) -> u64 {
        self.0.call(n) + self.1
    }
}

pub struct AddLayer(u64);

impl<S> Layer<S> for AddLayer {
    type Service = Add<S>;
    fn layer(&self, inner: S) -> Add<S> {
        Add(inner, self.0)
    }
}

pub struct Times<S>(S, u64);

impl<S: Service> Service for Times<S> {
    fn call(&mut self, n: u64) -> u64 {
        self.0.call(n) * self.1
    }
}

pub struct TimesLayer(u64);

impl<S> Layer<S> for TimesLayer {
    type Service = Times<S>;
    fn layer(&self, inner: S) -> Times<S> {
        Times(inner, self.0)
    }
}

pub struct Identity;

impl<S> Layer<S> for Identity {
    type Service = S;
    fn layer(&self, inner: S) -> S {
        inner
    }
}

pub struct Stack<Inner, Outer> {
    inner: Inner,
    outer: Outer,
}

impl<S, Inner, Outer> Layer<S> for Stack<Inner, Outer>
where
    Inner: Layer<S>,
    Outer: Layer<Inner::Service>,
{
    type Service = Outer::Service;
    fn layer(&self, service: S) -> Self::Service {
        let inner = self.inner.layer(service);
        self.outer.layer(inner)
    }
}

pub struct Builder<L>(L);

impl<L> Builder<L> {
    pub fn with<T>(self, outer: T) -> Builder<Stack<L, T>> {
        Builder(Stack { inner: self.0, outer })
    }
    pub fn service<S>(&self, service: S) -> L::Service
    where
        L: Layer<S>,
    {
        self.0.layer(service)
    }
}

fn main() {
    let three = Builder(Identity).with(AddLayer(1)).with(TimesLayer(2)).with(AddLayer(3));
    println!("{}", three.service(Base).call(5));
    let six = three.with(TimesLayer(3)).with(AddLayer(4)).with(TimesLayer(5));
    println!("{}", six.service(Base).call(5));
    let all = six.with(AddLayer(5)).with(TimesLayer(2)).with(AddLayer(6)).with(TimesLayer(3)).with(AddLayer(7)).with(TimesLayer(2));
    println!("{}", all.service(Base).call(5));
}
