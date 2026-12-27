// A type that hands a question on to a generic one it holds, over a type that is of a trait made for functions, as
// futures-util's NextIfEq asks NextIf<St, NextIfEqFn<..>>.
use std::marker::PhantomData;

trait FnOnce1<A> {
    type Output;
    fn call_once(self, arg: A) -> Self::Output;
}

impl<T, A, R> FnOnce1<A> for T
where
    T: FnOnce(A) -> R,
{
    type Output = R;
    fn call_once(self, arg: A) -> R {
        self(arg)
    }
}

trait Source {
    type Item;
    fn next(&mut self) -> Option<Self::Item>;
}

trait Fused {
    fn is_done(&self) -> bool;
}

struct Count(u32);

impl Source for Count {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        self.0 += 1;
        Some(self.0)
    }
}

struct NextIf<'a, S: Source, F> {
    inner: Option<(&'a mut S, F)>,
}

impl<S: Source, F: for<'x> FnOnce1<&'x S::Item, Output = bool>> Fused for NextIf<'_, S, F> {
    fn is_done(&self) -> bool {
        self.inner.is_none()
    }
}

struct EqFn<'a, T: ?Sized, Item> {
    expected: &'a T,
    _next: PhantomData<Item>,
}

impl<T: ?Sized, Item: PartialEq<T>> FnOnce1<&Item> for EqFn<'_, T, Item> {
    type Output = bool;
    fn call_once(self, next: &Item) -> bool {
        next == self.expected
    }
}

struct NextIfEq<'a, S: Source, T: ?Sized> {
    inner: NextIf<'a, S, EqFn<'a, T, S::Item>>,
}

impl<S: Source, T: ?Sized> Fused for NextIfEq<'_, S, T>
where
    S::Item: PartialEq<T>,
{
    fn is_done(&self) -> bool {
        self.inner.is_done()
    }
}

fn main() {
    let mut count = Count(0);
    println!("{:?}", count.next());
    let one = 1u32;
    let equal = EqFn { expected: &one, _next: PhantomData::<u32> };
    println!("{}", equal.call_once(&1));
    let asked = NextIfEq { inner: NextIf { inner: Some((&mut count, EqFn { expected: &one, _next: PhantomData })) } };
    println!("{}", asked.is_done());
    let done: NextIfEq<Count, u32> = NextIfEq { inner: NextIf { inner: None } };
    println!("{}", done.is_done());
}
