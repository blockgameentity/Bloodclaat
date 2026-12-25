// The blocks a macro writes for types with constant parameters, as `deranged`'s ranged integers.

macro_rules! ranged {
    ($($name:ident $int:ty)*) => {$(
        struct $name<const MIN: $int, const MAX: $int>($int);

        impl<const MIN: $int, const MAX: $int> $name<MIN, MAX> {
            const STEP: $int = 1;

            fn new(value: $int) -> Option<Self> {
                if value < MIN || value > MAX { None } else { Some(Self(value)) }
            }

            fn get(&self) -> $int {
                self.0
            }

            fn above(&self) -> $int {
                self.0 - MIN
            }
        }
    )*};
}

ranged! { Small u8 Wide u32 }

fn main() {
    match Small::<2, 9>::new(5) {
        Some(n) => println!("{} {} {}", n.get(), n.above(), Small::<2, 9>::STEP),
        None => println!("out"),
    }
    match Wide::<10, 1000>::new(5) {
        Some(n) => println!("{} {} {}", n.get(), n.above(), Wide::<10, 1000>::STEP),
        None => println!("out {}", Wide::<10, 1000>::STEP),
    }
}
