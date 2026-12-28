//@ gap: a number lent from a parameter
// A trait's method answers `&Self::Output` where `Self` is a number, as yoke's `Yokeable` does for each kind of number.
trait Lends<'a>: 'static {
    type Output: 'a;
    fn transform(&'a self) -> &'a Self::Output;
    fn transform_owned(self) -> Self::Output;
}
macro_rules! lends {
    ($($t:ty),*) => { $(impl<'a> Lends<'a> for $t {
        type Output = $t;
        fn transform(&self) -> &Self::Output { self }
        fn transform_owned(self) -> Self::Output { self }
    })* };
}
lends!((), u8, u16, u32, u64, i8, i32, i64, bool, char);

struct Held<T> { value: T }
impl<T: for<'a> Lends<'a>> Held<T> {
    fn get(&self) -> &<T as Lends<'_>>::Output { self.value.transform() }
}

fn main() {
    println!("{} {}", Held { value: 7u8 }.get(), Held { value: -9i64 }.get());
    println!("{} {}", Held { value: true }.get(), 'x'.transform());
    println!("{:?} {}", ().transform(), 300u16.transform_owned() + *4u16.transform());
}
