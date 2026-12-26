//! `where Map<W, OkFn<F>>: Ended`, as `futures`' `MapOk` has: what the inner impl asks names a `T` and an `E` that the
//! outer type has no parameter for. The impl is a gap by name, and what does not use it is translated.
//@ gap: a bound that only a type inside this one can name
pub trait Work {
    type Output;
    fn run(&self) -> Self::Output;
}

pub trait Once<A> {
    fn once(&self, a: A) -> u32;
}

pub trait Ended {
    fn ended(&self) -> bool;
}

pub struct Half(u32);

impl Work for Half {
    type Output = Result<u32, String>;
    fn run(&self) -> Result<u32, String> {
        if self.0 % 2 == 0 { Ok(self.0 / 2) } else { Err("odd".to_string()) }
    }
}

pub struct AddOne;

impl Once<u32> for AddOne {
    fn once(&self, a: u32) -> u32 {
        a + 1
    }
}

pub struct OkFn<F>(F);

impl<F, T, E> Once<Result<T, E>> for OkFn<F>
where
    F: Once<T>,
{
    fn once(&self, a: Result<T, E>) -> u32 {
        match a {
            Ok(x) => self.0.once(x),
            Err(_) => 0,
        }
    }
}

pub struct Map<W, F> {
    work: W,
    f: F,
    done: bool,
}

impl<W, F> Ended for Map<W, F>
where
    W: Work,
    F: Once<W::Output>,
{
    fn ended(&self) -> bool {
        self.done
    }
}

pub struct MapOk<W, F> {
    inner: Map<W, OkFn<F>>,
}

impl<W, F> Ended for MapOk<W, F>
where
    Map<W, OkFn<F>>: Ended,
{
    fn ended(&self) -> bool {
        self.inner.ended()
    }
}

fn main() {
    let map = MapOk { inner: Map { work: Half(4), f: OkFn(AddOne), done: true } };
    println!("{:?}", map.inner.work.run());
    println!("{}", map.inner.f.0.once(1));
    println!("{}", map.ended());
}
