// A blanket over a trait whose method has effects, for a generic type at several arguments, held by
// a dyn: as clap's `AnyValueParser` over `RangedI64ValueParser<T>`.
use std::marker::PhantomData;

trait Typed {
    type Value: std::fmt::Display;
    fn parse(&self, n: i64) -> Result<Self::Value, String>;
}

trait Any_ {
    fn parse_any(&self, n: i64) -> String;
}

struct Ranged<T> {
    low: i64,
    target: PhantomData<T>,
}

impl<T: TryFrom<i64> + std::fmt::Display> Typed for Ranged<T> {
    type Value = T;

    fn parse(&self, n: i64) -> Result<T, String> {
        println!("parsing {n}");
        if n < self.low {
            return Err(format!("{n} is low"));
        }
        T::try_from(n).map_err(|_| format!("{n} does not fit"))
    }
}

impl<P: Typed + Send + Sync + 'static> Any_ for P {
    fn parse_any(&self, n: i64) -> String {
        match Typed::parse(self, n) {
            Ok(v) => v.to_string(),
            Err(e) => e,
        }
    }
}

fn main() {
    let parsers: Vec<Box<dyn Any_>> = vec![
        Box::new(Ranged::<u8> { low: 1, target: PhantomData }),
        Box::new(Ranged::<u32> { low: 0, target: PhantomData }),
    ];
    for p in &parsers {
        for n in [0, 300] {
            println!("{}", p.parse_any(n));
        }
    }
}
