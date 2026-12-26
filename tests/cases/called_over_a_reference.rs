//! A trait for what can be called, with its argument as a parameter, for a type that takes the argument by
//! reference: as the `FnOnce1<&A> for InspectFn<F>` of futures.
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

pub struct OkFn<F>(F);

impl<'a, F, T, E> CallOnce<&'a Result<T, E>> for OkFn<F>
where
    F: CallOnce<&'a T, Output = ()>,
{
    type Output = ();
    fn call_once(self, arg: &'a Result<T, E>) {
        if let Ok(x) = arg {
            self.0.call_once(x)
        }
    }
}

impl<'a, F, T, E> CallMut<&'a Result<T, E>> for OkFn<F>
where
    F: CallMut<&'a T, Output = ()>,
{
    fn call_mut(&mut self, arg: &'a Result<T, E>) {
        if let Ok(x) = arg {
            self.0.call_mut(x)
        }
    }
}

/// What is called here is a struct, not a closure.
pub struct Longest;

impl<'a> CallOnce<&'a String> for Longest {
    type Output = ();
    fn call_once(self, arg: &'a String) {
        std::hint::black_box(arg.len());
    }
}

pub struct Count(u32);
impl<'a> CallOnce<&'a String> for Count { type Output = (); fn call_once(self, arg: &'a String) { println!("once {arg}"); } }
impl<'a> CallMut<&'a String> for Count { fn call_mut(&mut self, arg: &'a String) { self.0 += arg.len() as u32; } }
fn main() {
    let good: Result<String, u32> = Ok("abc".to_string());
    OkFn(Longest).call_once(&good);
    let bad: Result<String, u32> = Err(4);
    let mut seen = OkFn(OkFn(Count(0)));
    let deep: Result<Result<String, u32>, u8> = Ok(good.clone());
    seen.call_mut(&deep); seen.call_mut(&deep); let other: Result<Result<String, u32>, u8> = Ok(bad); seen.call_mut(&other);
    println!("{good:?} {}", seen.0.0.0);
}
