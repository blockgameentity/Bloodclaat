//! futures' `NextIfEq`, a type parameter still open in what it compares, asks the `NextIf` it holds whether it has ended. Another
//! type prints there, so the method is a function of its own in every impl. That of `NextIf` does nothing with `F`, so it may
//! not ask `F: Call1<..>` of it: Blood has no impl for an `EqFn<T, Item>` over open parameters, only for the types it is made of.
use std::marker::PhantomData;

trait Call1<A> {
    type Output;
    fn call_once(self, arg: A) -> Self::Output;
}

impl<T, A, R> Call1<A> for T
where
    T: FnOnce(A) -> R,
{
    type Output = R;
    fn call_once(self, arg: A) -> R {
        self(arg)
    }
}

trait Ends {
    fn is_terminated(&self) -> bool;
}

struct NextIf<'a, F, Item> {
    inner: Option<(&'a Vec<Item>, F)>,
}

impl<F, Item> Ends for NextIf<'_, F, Item>
where
    F: for<'a> Call1<&'a Item, Output = bool>,
{
    fn is_terminated(&self) -> bool {
        self.inner.is_none()
    }
}

struct EqFn<'a, T: ?Sized, Item> {
    expected: &'a T,
    _next: PhantomData<Item>,
}

impl<T, Item> Call1<&Item> for EqFn<'_, T, Item>
where
    T: ?Sized,
    Item: PartialEq<T>,
{
    type Output = bool;
    fn call_once(self, next: &Item) -> bool {
        next == self.expected
    }
}

struct NextIfEq<'a, T: ?Sized, Item> {
    inner: NextIf<'a, EqFn<'a, T, Item>, Item>,
}

impl<T, Item> Ends for NextIfEq<'_, T, Item>
where
    T: ?Sized,
    Item: PartialEq<T>,
{
    fn is_terminated(&self) -> bool {
        self.inner.is_terminated()
    }
}

/// The one whose answer needs effects.
struct Told(bool);

impl Ends for Told {
    fn is_terminated(&self) -> bool {
        println!("asked");
        self.0
    }
}

fn both<A: Ends, B: Ends>(a: &A, b: &B) -> bool {
    a.is_terminated() && b.is_terminated()
}

fn main() {
    let list = vec![1u32, 2];
    let made = || EqFn { expected: &1u32, _next: PhantomData };
    let eq = NextIfEq { inner: NextIf { inner: Some((&list, made())) } };
    println!("{} {}", eq.is_terminated(), made().call_once(&list[0]));
    let over = NextIfEq::<u32, u32> { inner: NextIf { inner: None } };
    println!("{} {}", over.is_terminated(), both(&Told(true), &over));
    println!("{}", both(&eq, &Told(false)));
}
