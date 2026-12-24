//! Visitors a generic method declares in a block a macro wrote in another module, as serde's for numbers.
pub mod seed {
    pub trait Visit {
        type Value;
        fn visit_u(self, x: u64) -> Self::Value;
    }

    pub trait Source {
        fn get(self) -> u64;
        fn drive<V: Visit>(self, v: V) -> V::Value
        where
            Self: Sized,
        {
            v.visit_u(self.get())
        }
    }

    pub trait Take: Sized {
        fn take<S: Source>(from: S) -> Self;
    }
}

mod impls {
    use crate::seed::{Source, Take, Visit};

    macro_rules! own {
        ($ty:ident) => {
            fn visit_u(self, x: u64) -> Self::Value {
                x as $ty
            }
        };
    }

    macro_rules! take_num {
        ($t:ident) => {
            impl Take for $t {
                fn take<S: Source>(from: S) -> $t {
                    struct Primitive;
                    impl Visit for Primitive {
                        type Value = $t;
                        own!($t);
                    }
                    from.drive(Primitive)
                }
            }
        };
    }

    take_num!(u8);
    take_num!(u16);
    take_num!(u32);
}

struct Given(u64);

impl seed::Source for Given {
    fn get(self) -> u64 {
        self.0
    }
}

pub fn run() -> String {
    use seed::Take;
    format!("{} {} {}", u8::take(Given(300)), u16::take(Given(70000)), u32::take(Given(5)))
}
