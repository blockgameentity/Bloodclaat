// A macro writes one impl per unit, whose method takes `impl MultipleOf<Self, Output>`, and the constant has the type
// an argument of the trait gives: time_core's units.
trait MultipleOf<T, Output> {
    const VALUE: Output;
}

macro_rules! declare {
    ($($unit:ident)+) => {$(
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub struct $unit<const N: u128 = 1>;
    )+};
}

declare! { Day Hour Second }

const fn multiple_of_value<T, U, Output>(_: T) -> Output
where
    T: MultipleOf<U, Output> + Copy,
{
    T::VALUE
}

macro_rules! units {
    ($($small:ident per { $($large:ident: $($int:ty)|+ = $value:expr; $($float:ty)|+ = $wide:expr;)+ })*) => {$(
        impl $small<1> {
            const fn per_t<Output>(larger: impl MultipleOf<Self, Output> + Copy) -> Output {
                multiple_of_value(larger)
            }
        }
        $(
            $(impl MultipleOf<$small, $int> for $large {
                const VALUE: $int = $value;
            })+
            $(impl MultipleOf<$small, $float> for $large {
                const VALUE: $float = $wide;
            })+
        )+
    )*};
}

units! {
    Second per {
        Hour: u16|u32|u64|i128 = 3_600; f32|f64 = 3_600.;
        Day: u32|u64|i128 = 86_400; f32|f64 = 86_400.;
    }
    Hour per {
        Day: u8|u32|u64 = 24; f32|f64 = 24.;
    }
}

const HOURS: u32 = Hour::per_t::<u32>(Day);

fn main() {
    println!("{}", 200_000 / Second::per_t::<u64>(Day));
    println!("{}", Second::per_t::<u32>(Hour) + HOURS);
    println!("{}", Second::per_t::<i128>(Hour) * -2);
    println!("{:?}", 1.5 * Hour::per_t::<f64>(Day));
    let hour: u16 = Second::per_t(Hour);
    println!("{} {:?}", hour, Day::<1>);
}
