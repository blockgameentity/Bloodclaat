//! Structs of one name declared in functions, by hand and by a macro, each with its own impl.
pub trait Visit {
    type Value;
    fn visit(&self, x: u64) -> Self::Value;
}

pub trait Take: Sized {
    fn take(x: u64) -> Self;
}

macro_rules! take_num {
    ($t:ident) => {
        impl Take for $t {
            fn take(x: u64) -> $t {
                struct Primitive;
                impl Visit for Primitive {
                    type Value = $t;
                    fn visit(&self, x: u64) -> $t {
                        x as $t
                    }
                }
                Primitive.visit(x)
            }
        }
    };
}

take_num!(u8);
take_num!(u16);
take_num!(u32);

pub trait Count {
    fn count(&self, x: u64) -> u64;
}

fn one(x: u64) -> u64 {
    struct Counter;
    impl Count for Counter {
        fn count(&self, x: u64) -> u64 {
            x + 1
        }
    }
    Counter.count(x)
}

fn two(x: u64) -> u64 {
    struct Counter;
    impl Count for Counter {
        fn count(&self, x: u64) -> u64 {
            x + 2
        }
    }
    Counter.count(x)
}

pub fn run() -> String {
    format!("{} {} {} {} {}", u8::take(300), u16::take(70000), u32::take(5), one(1), two(1))
}
