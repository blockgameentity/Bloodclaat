//! `where Flat<Map<S, F>, U>: Done`, as the `FlatMap<St, U, F>` of futures-util says it: `U` is what `F` answers, which
//! only `Steps`, above `Done`, and `CallOnce`, above `CallMut`, have a name for.
pub trait Steps {
    type Item;
    fn step(&mut self) -> Option<Self::Item>;
}

pub trait Done: Steps {
    fn done(&self) -> bool;
}

pub trait CallOnce<A> {
    type Output;
    fn call_once(self, arg: A) -> Self::Output;
}

pub trait CallMut<A>: CallOnce<A> {
    fn call_mut(&mut self, arg: A) -> Self::Output;
}

pub struct Count(u32);

impl Steps for Count {
    type Item = u32;
    fn step(&mut self) -> Option<u32> {
        if self.0 == 0 {
            return None;
        }
        self.0 -= 1;
        Some(self.0)
    }
}

impl Done for Count {
    fn done(&self) -> bool {
        self.0 == 0
    }
}

/// What is called is a struct, not a closure.
pub struct Twice(u32);

impl CallOnce<u32> for Twice {
    type Output = Count;
    fn call_once(self, arg: u32) -> Count {
        Count(arg * 2 + self.0)
    }
}

impl CallMut<u32> for Twice {
    fn call_mut(&mut self, arg: u32) -> Count {
        self.0 += 1;
        Count(arg * 2)
    }
}

pub struct Map<S, F> {
    of: S,
    f: F,
}

impl<S: Steps, F: CallMut<S::Item>> Steps for Map<S, F> {
    type Item = F::Output;
    fn step(&mut self) -> Option<F::Output> {
        match self.of.step() {
            Some(x) => Some(self.f.call_mut(x)),
            None => None,
        }
    }
}

impl<S: Done, F: CallMut<S::Item>> Done for Map<S, F> {
    fn done(&self) -> bool {
        self.of.done()
    }
}

pub struct Flat<S, U> {
    of: S,
    now: Option<U>,
}

impl<S> Steps for Flat<S, S::Item>
where
    S: Steps,
    S::Item: Steps,
{
    type Item = <S::Item as Steps>::Item;
    fn step(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(now) = &mut self.now {
                if let Some(x) = now.step() {
                    return Some(x);
                }
                self.now = None;
            }
            match self.of.step() {
                Some(next) => self.now = Some(next),
                None => return None,
            }
        }
    }
}

impl<S> Done for Flat<S, S::Item>
where
    S: Done,
    S::Item: Steps,
{
    fn done(&self) -> bool {
        self.now.is_none() && self.of.done()
    }
}

pub struct FlatMap<S, U, F> {
    inner: Flat<Map<S, F>, U>,
}

impl<S, U, F> Steps for FlatMap<S, U, F>
where
    Flat<Map<S, F>, U>: Steps,
{
    type Item = <Flat<Map<S, F>, U> as Steps>::Item;
    fn step(&mut self) -> Option<Self::Item> {
        self.inner.step()
    }
}

impl<S, U, F> Done for FlatMap<S, U, F>
where
    Flat<Map<S, F>, U>: Done,
{
    fn done(&self) -> bool {
        self.inner.done()
    }
}

fn main() {
    println!("{}", Twice(1).call_once(3).0);
    let mut flat = Flat { of: Map { of: Count(3), f: Twice(0) }, now: None };
    while let Some(x) = flat.step() {
        println!("{x} {}", flat.done());
    }
    println!("{} {}", flat.done(), flat.of.f.0);
    let all = FlatMap { inner: flat };
    println!("{}", all.done());
    let other = FlatMap { inner: Flat { of: Map { of: Count(2), f: Twice(0) }, now: None } };
    println!("{} {}", other.done(), other.inner.of.f.0);
}
