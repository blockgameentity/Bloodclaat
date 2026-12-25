// The same from a method of a trait that the type has, copied for each type it is used at, as clap's
// `RangedI64ValueParser`.
use std::error::Error;
use std::marker::PhantomData;
use std::ops::{Bound, RangeBounds};

#[derive(Clone)]
struct Ranged<T> {
    bounds: (Bound<i64>, Bound<i64>),
    target: PhantomData<T>,
}

impl<T: TryFrom<i64> + Clone> Ranged<T>
where
    <T as TryFrom<i64>>::Error: Send + Sync + 'static + Error,
{
    fn new<B: RangeBounds<i64>>(range: B) -> Self {
        Self {
            bounds: (range.start_bound().cloned(), range.end_bound().cloned()),
            target: PhantomData,
        }
    }

}

trait Parse {
    type Value;
    fn parse(&self, raw: &str) -> Result<Self::Value, Box<dyn Error + Send + Sync>>;
}

impl<T: TryFrom<i64> + Clone> Parse for Ranged<T>
where
    <T as TryFrom<i64>>::Error: Send + Sync + 'static + Error,
{
    type Value = T;

    fn parse(&self, raw: &str) -> Result<Self::Value, Box<dyn Error + Send + Sync>> {
        let value: i64 = raw.parse::<i64>()?;
        if !self.bounds.contains(&value) {
            return Err(format!("{value} is not in bounds").into());
        }
        let value: Result<T, _> = value.try_into();
        let value = value.map_err(|err| Box::new(err) as Box<dyn Error + Send + Sync>)?;
        Ok(value)
    }
}

fn main() {
    let small: Ranged<u8> = Ranged::new(1..);
    let any: Ranged<u32> = Ranged::new(..=10);
    for raw in ["0", "7", "300", "x", "-1"] {
        match small.parse(raw) {
            Ok(n) => println!("u8 {n}"),
            Err(e) => println!("u8 {e}"),
        }
        match any.parse(raw) {
            Ok(n) => println!("u32 {n}"),
            Err(e) => println!("u32 {e}"),
        }
    }
}
