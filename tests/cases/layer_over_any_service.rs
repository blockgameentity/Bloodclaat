//! `impl<S> Layer<S> for AddLayer`, as every layer of `tower` is: only the trait's argument says what `S` is, and the
//! trait has an associated type. Called on the layer itself, through a bound, and through a stack of two.
pub trait Service {
    fn call(&mut self, n: u32) -> u32;
}

pub trait Layer<S> {
    type Service;
    fn layer(&self, inner: S) -> Self::Service;
}

pub struct Base(u32);

impl Service for Base {
    fn call(&mut self, n: u32) -> u32 {
        self.0 += 1;
        n + self.0
    }
}

pub struct Add<S> {
    inner: S,
    by: u32,
}

impl<S: Service> Service for Add<S> {
    fn call(&mut self, n: u32) -> u32 {
        self.inner.call(n) + self.by
    }
}

#[derive(Clone)]
pub struct AddLayer {
    by: u32,
}

impl<S> Layer<S> for AddLayer {
    type Service = Add<S>;
    fn layer(&self, inner: S) -> Add<S> {
        Add { inner, by: self.by }
    }
}

pub struct Times<S> {
    inner: S,
    by: u32,
}

impl<S: Service> Service for Times<S> {
    fn call(&mut self, n: u32) -> u32 {
        self.inner.call(n) * self.by
    }
}

#[derive(Clone)]
pub struct TimesLayer {
    by: u32,
}

impl<S> Layer<S> for TimesLayer {
    type Service = Times<S>;
    fn layer(&self, inner: S) -> Self::Service {
        Times { inner, by: self.by }
    }
}

/// `tower_layer::Stack`.
#[derive(Clone)]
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

pub fn wrapped<S, L: Layer<S>>(layer: &L, service: S) -> L::Service {
    layer.layer(service)
}

pub fn answer<S, L>(layer: L, service: S, n: u32) -> u32
where
    L: Layer<S>,
    L::Service: Service,
{
    let mut made = layer.layer(service);
    made.call(n) + made.call(n)
}

fn main() {
    let add = AddLayer { by: 10 };
    let mut one = add.layer(Base(0));
    println!("{} {}", one.call(1), one.call(1));
    let mut two = wrapped(&TimesLayer { by: 3 }, one);
    println!("{} {}", two.call(1), two.call(2));
    println!("{}", answer(add.clone(), Base(5), 1));
    let stack = Stack { inner: add, outer: TimesLayer { by: 2 } };
    let mut both = stack.layer(Base(0));
    println!("{}", both.call(1));
    println!("{}", answer(stack, Base(7), 1));
}
