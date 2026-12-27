// `impl<F: Fut> Fused for Flat<F, F::Ok>`, and another type over two parameters that hands the trait on to it, as
// futures' `FlattenSink` to its `TryFlatten`: the second parameter is what the first says its `Ok` is.
trait Fut {
    type Ok;
    fn run(&self) -> Self::Ok;
}

trait Fused {
    fn is_terminated(&self) -> bool;
}

struct Flat<A, B> {
    first: Option<A>,
    second: Option<B>,
}

impl<F: Fut> Fused for Flat<F, F::Ok>
where
    F::Ok: Fused,
{
    fn is_terminated(&self) -> bool {
        self.first.is_none() && self.second.as_ref().map_or(true, |s| s.is_terminated())
    }
}

struct Sink<A, B> {
    inner: Flat<A, B>,
}

impl<A, B> Fused for Sink<A, B>
where
    Flat<A, B>: Fused,
{
    fn is_terminated(&self) -> bool {
        self.inner.is_terminated()
    }
}

struct Num(u32);

impl Fut for Num {
    type Ok = Count;
    fn run(&self) -> Count {
        Count(self.0)
    }
}

struct Count(u32);

impl Fused for Count {
    fn is_terminated(&self) -> bool {
        self.0 == 0
    }
}

fn main() {
    let n = Num(0);
    let made = n.run();
    println!("{}", Sink { inner: Flat { first: Some(n), second: None } }.is_terminated());
    println!("{}", Sink::<Num, Count> { inner: Flat { first: None, second: Some(made) } }.is_terminated());
}
