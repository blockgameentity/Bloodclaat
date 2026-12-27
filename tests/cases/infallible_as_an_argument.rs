//! A function that is told `Infallible` for a type of its own by the field its answer goes to, as `NeverError` of
//! futures-util holds a `Map<Fut, OkFn<Never>>` made with `ok_fn()`.
use std::convert::Infallible;
use std::marker::PhantomData;

struct OkFn<E>(PhantomData<fn(E)>);

impl<E> Default for OkFn<E> {
    fn default() -> Self {
        OkFn(PhantomData)
    }
}

impl<E> OkFn<E> {
    fn call<A>(&self, arg: A) -> Result<A, E> {
        Ok(arg)
    }
}

fn ok_fn<E>() -> OkFn<E> {
    OkFn::default()
}

struct Map<T, F> {
    of: T,
    by: F,
}

impl<T, F> Map<T, F> {
    fn new(of: T, by: F) -> Self {
        Map { of, by }
    }
}

struct NeverError<T> {
    inner: Map<T, OkFn<Infallible>>,
}

struct UnitError<T> {
    inner: Map<T, OkFn<()>>,
}

impl<T: Clone> NeverError<T> {
    fn new(of: T) -> Self {
        NeverError { inner: Map::new(of, ok_fn()) }
    }
    fn get(&self) -> T {
        match self.inner.by.call(self.inner.of.clone()) {
            Ok(v) => v,
            Err(e) => match e {},
        }
    }
}

impl<T: Clone> UnitError<T> {
    fn new(of: T) -> Self {
        let by = ok_fn();
        UnitError { inner: Map::new(of, by) }
    }
    fn get(&self) -> Option<T> {
        self.inner.by.call(self.inner.of.clone()).ok()
    }
}

pub fn run() -> String {
    format!("{} {:?}", NeverError::new(3u8).get(), UnitError::new("x".to_string()).get())
}
