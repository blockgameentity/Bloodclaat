// Integers held within bounds, one type per width by a macro, and their optional twins: deranged.
use std::hint::assert_unchecked;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Unsafe<T>(T);

impl<T> Unsafe<T> {
    const unsafe fn new(value: T) -> Self {
        Self(value)
    }
    const fn get(&self) -> &T {
        &self.0
    }
}

macro_rules! ranged {
    ($($name:ident $optional:ident $int:ident;)*) => {$(
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
        pub struct $name<const MIN: $int, const MAX: $int>(Unsafe<$int>);

        #[derive(Clone, Copy, PartialEq, Eq)]
        pub struct $optional<const MIN: $int, const MAX: $int>($int);

        impl<const MIN: $int, const MAX: $int> $name<MIN, MAX> {
            pub const MIN: Self = Self::new_static::<MIN>();

            pub const fn new_static<const VALUE: $int>() -> Self {
                const { assert!(MIN <= VALUE); assert!(VALUE <= MAX); }
                unsafe { Self::new_unchecked(VALUE) }
            }

            pub const unsafe fn new_unchecked(value: $int) -> Self {
                const { assert!(MIN <= MAX); }
                unsafe {
                    assert_unchecked(MIN <= value && value <= MAX);
                    Self(Unsafe::new(value))
                }
            }

            pub const fn get(self) -> $int {
                const { assert!(MIN <= MAX); }
                unsafe { assert_unchecked(MIN <= *self.0.get() && *self.0.get() <= MAX) };
                *self.0.get()
            }

            pub const fn get_ref(&self) -> &$int {
                let value = self.0.get();
                unsafe { assert_unchecked(MIN <= *value && *value <= MAX) };
                value
            }

            pub const fn new(value: $int) -> Option<Self> {
                if value < MIN || value > MAX { None } else { Some(unsafe { Self::new_unchecked(value) }) }
            }

            pub const fn expand<const LOW: $int, const HIGH: $int>(self) -> $name<LOW, HIGH> {
                const { assert!(LOW <= MIN); assert!(MAX <= HIGH); }
                unsafe { $name::new_unchecked(self.get()) }
            }
        }

        impl<const MIN: $int, const MAX: $int> $optional<MIN, MAX> {
            const NICHE: $int = match (MIN, MAX) {
                ($int::MIN, $int::MAX) => panic!("type has no niche"),
                ($int::MIN, _) => $int::MAX,
                (_, _) => $int::MIN,
            };

            #[allow(non_upper_case_globals)]
            pub const None: Self = Self(Self::NICHE);

            #[allow(non_snake_case)]
            pub const fn Some(value: $name<MIN, MAX>) -> Self {
                Self(value.get())
            }

            pub const fn get(self) -> Option<$name<MIN, MAX>> {
                if self.0 == Self::NICHE { None } else { Some(unsafe { $name::new_unchecked(self.0) }) }
            }
        }

        impl<const MIN: $int, const MAX: $int> From<$name<MIN, MAX>> for $int {
            fn from(value: $name<MIN, MAX>) -> Self {
                value.get()
            }
        }

        impl<const MIN: $int, const MAX: $int> std::fmt::Debug for $name<MIN, MAX> {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                self.get().fmt(f)
            }
        }
    )*};
}

ranged! {
    RangedU8 OptionRangedU8 u8;
    RangedU16 OptionRangedU16 u16;
    RangedI32 OptionRangedI32 i32;
}

struct Parts {
    day: OptionRangedU16<1, 366>,
    hour: OptionRangedU8<0, 23>,
    year: OptionRangedI32<-9999, 9999>,
}

fn main() {
    let mut parts = Parts { day: OptionRangedU16::None, hour: OptionRangedU8::None, year: OptionRangedI32::None };
    println!("{:?} {:?} {:?}", parts.day.get(), parts.hour.get(), parts.year.get());
    for n in [0, 1, 366, 367] {
        if let Some(day) = RangedU16::<1, 366>::new(n) {
            parts.day = OptionRangedU16::Some(day);
            let wide: RangedU16<0, 1000> = day.expand();
            println!("{:?} {:?} {} {}", parts.day.get(), wide, u16::from(day), u16::from(wide));
        }
    }
    parts.hour = OptionRangedU8::Some(RangedU8::<0, 23>::MIN);
    println!("{:?} {}", parts.hour.get(), RangedU8::<3, 9>::MIN.get_ref());
    if let Some(year) = RangedI32::<-9999, 9999>::new(-44) {
        parts.year = OptionRangedI32::Some(year);
    }
    println!("{:?} {}", parts.year.get(), parts.year == OptionRangedI32::None);
    println!("{} {}", u8::from(RangedU8::<3, 9>::MIN), i32::from(RangedI32::<-7, 7>::MIN));
    println!("{:?}", RangedU16::<2, 5>::MIN);
}
