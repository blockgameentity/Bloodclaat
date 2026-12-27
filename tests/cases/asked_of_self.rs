//! `where Self: CallOnce<A>` on an impl for a type of the program, as the `IntoFn<T>` of futures-util: what the impl of that
//! trait asks of `A` is asked here too.
use std::marker::PhantomData;

pub trait CallOnce<A> {
    type Output;
    fn call_once(self, arg: A) -> Self::Output;
}

pub trait CallMut<A>: CallOnce<A> {
    fn call_mut(&mut self, arg: A) -> Self::Output;
}

pub trait Weigh {
    fn weigh(&self) -> u32;
}

impl Weigh for u8 {
    fn weigh(&self) -> u32 {
        u32::from(*self) * 2
    }
}

pub struct IntoFn<T>(PhantomData<fn() -> T>);

impl<T> Copy for IntoFn<T> {}
impl<T> Clone for IntoFn<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<A, T> CallOnce<A> for IntoFn<T>
where
    A: Into<T>,
{
    type Output = T;
    fn call_once(self, arg: A) -> T {
        arg.into()
    }
}

impl<T, A> CallMut<A> for IntoFn<T>
where
    Self: CallOnce<A>,
{
    fn call_mut(&mut self, arg: A) -> Self::Output {
        self.call_once(arg)
    }
}

#[derive(Clone, Copy)]
pub struct Weight<T>(PhantomData<T>);

impl<A: Weigh, T> CallOnce<A> for Weight<T> {
    type Output = u32;
    fn call_once(self, arg: A) -> u32 {
        arg.weigh()
    }
}

impl<T: Copy, A> CallMut<A> for Weight<T>
where
    Self: CallOnce<A>,
{
    fn call_mut(&mut self, arg: A) -> Self::Output {
        self.call_once(arg)
    }
}

fn main() {
    let mut wide: IntoFn<u64> = IntoFn(PhantomData);
    println!("{} {}", wide.call_mut(7u32), wide.call_once(9u8));
    let mut text: IntoFn<String> = IntoFn(PhantomData);
    println!("{}", text.call_mut("abc"));
    let mut weight: Weight<u8> = Weight(PhantomData);
    println!("{}", weight.call_mut(21u8));
}
