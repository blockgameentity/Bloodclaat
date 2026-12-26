//@ gap: associated type Fut_Output
// An impl whose bound names what another parameter answers, as futures' `F: FnOnce1<Fut::Output>`: the
// head cannot name it, which has to be said and must leave no unbound name behind.
use std::future::Future;

pub trait FnOnce1<A> {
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

pub trait Ended {
    fn is_ended(&self) -> bool;
}

pub enum Map<Fut, F> {
    Waiting { future: Fut, f: F },
    Done,
}

impl<Fut, F, T> Ended for Map<Fut, F>
where
    Fut: Future,
    F: FnOnce1<Fut::Output, Output = T>,
{
    fn is_ended(&self) -> bool {
        match self {
            Self::Waiting { .. } => false,
            Self::Done => true,
        }
    }
}

fn main() {
    println!("{}", 3.call());
}

trait Call {
    fn call(self) -> u8;
}

impl Call for u8 {
    fn call(self) -> u8 {
        self
    }
}
