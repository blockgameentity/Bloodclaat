//! A type that hands a question on to a generic one it holds, over a function wrapped in a struct, where the trait for
//! what can be called stands above another: the `Inspect` of futures-util, a `Map<St, InspectFn<F>>`.
pub trait CallOnce<A> {
    type Output;
    fn call_once(self, arg: A) -> Self::Output;
}

pub trait CallMut<A>: CallOnce<A> {
    fn call_mut(&mut self, arg: A) -> Self::Output;
}

impl<T, A, R> CallOnce<A> for T
where
    T: FnOnce(A) -> R,
{
    type Output = R;
    fn call_once(self, arg: A) -> R {
        self(arg)
    }
}

impl<T, A, R> CallMut<A> for T
where
    T: FnMut(A) -> R,
{
    fn call_mut(&mut self, arg: A) -> R {
        self(arg)
    }
}

pub trait Steps {
    type Item;
    fn step(&mut self) -> Option<Self::Item>;
}

pub trait Done {
    fn done(&self) -> bool;
}

pub struct Count(u32);

impl Steps for Count {
    type Item = u32;
    fn step(&mut self) -> Option<u32> {
        self.0 = self.0.checked_sub(1)?;
        Some(self.0)
    }
}

impl Done for Count {
    fn done(&self) -> bool {
        self.0 == 0
    }
}

pub struct Map<S, F> {
    of: S,
    f: F,
}

impl<S, F> Done for Map<S, F>
where
    S: Steps + Done,
    F: CallMut<S::Item>,
{
    fn done(&self) -> bool {
        self.of.done()
    }
}

pub struct Look<F>(F);

impl<F, A> CallOnce<A> for Look<F>
where
    F: for<'a> CallOnce<&'a A, Output = ()>,
{
    type Output = A;
    fn call_once(self, arg: A) -> A {
        self.0.call_once(&arg);
        arg
    }
}

impl<F, A> CallMut<A> for Look<F>
where
    F: for<'a> CallMut<&'a A, Output = ()>,
{
    fn call_mut(&mut self, arg: A) -> A {
        self.0.call_mut(&arg);
        arg
    }
}

pub struct Inspect<S, F> {
    inner: Map<S, Look<F>>,
}

impl<S, F> Done for Inspect<S, F>
where
    Map<S, Look<F>>: Done,
{
    fn done(&self) -> bool {
        self.inner.done()
    }
}

/// What is called here is a struct, not a closure.
pub struct Sum(u32);

impl<'a> CallOnce<&'a u32> for Sum {
    type Output = ();
    fn call_once(self, arg: &'a u32) {
        println!("once {arg}");
    }
}

impl<'a> CallMut<&'a u32> for Sum {
    fn call_mut(&mut self, arg: &'a u32) {
        self.0 += *arg;
    }
}

fn main() {
    let mut look = Look(Sum(1));
    println!("{} {}", look.call_mut(4u32), look.0.0);
    let mut count = Count(1);
    println!("{:?}", count.step());
    let all = Inspect { inner: Map { of: count, f: look } };
    println!("{} {}", all.done(), all.inner.f.0.0);
    let more = Inspect { inner: Map { of: Count(2), f: Look(Sum(0)) } };
    println!("{}", more.done());
}
