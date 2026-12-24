//! Visitors a macro declares in a function, alike but for their `type Value`, as serde's for numbers.
pub trait Visit {
    type Value;
    fn name(&self) -> u32;
    fn visit_u(self, x: u64) -> Self::Value;
}

fn drive<V: Visit>(v: V, x: u64) -> V::Value {
    v.visit_u(x)
}

pub trait Take: Sized {
    fn take(x: u64) -> Self;
}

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
            fn take(x: u64) -> $t {
                struct Primitive;
                impl Visit for Primitive {
                    type Value = $t;
                    fn name(&self) -> u32 {
                        1
                    }
                    own!($t);
                }
                drive(Primitive, x)
            }
        }
    };
}

take_num!(u8);
take_num!(u16);
take_num!(u32);

pub fn run() -> String {
    format!("{} {} {}", u8::take(300), u16::take(70000), u32::take(5))
}
