//! Visitors of one name declared in methods of two modules, with a generic method each.
pub trait Visit {
    fn visit<T: Into<u64>>(&self, x: T) -> u64;
}

pub trait Take {
    fn take(x: u32) -> u64;
}

pub mod one {
    use crate::{Take, Visit};

    pub struct Whole;

    impl Take for Whole {
        fn take(x: u32) -> u64 {
            struct Seen;
            impl Visit for Seen {
                fn visit<T: Into<u64>>(&self, x: T) -> u64 {
                    x.into() + 1
                }
            }
            Seen.visit(x)
        }
    }
}

pub mod two {
    use crate::{Take, Visit};

    pub struct Whole;

    impl Take for Whole {
        fn take(x: u32) -> u64 {
            struct Seen;
            impl Visit for Seen {
                fn visit<T: Into<u64>>(&self, x: T) -> u64 {
                    x.into() + 2
                }
            }
            Seen.visit(x)
        }
    }
}

pub fn run() -> String {
    format!("{} {}", one::Whole::take(10), two::Whole::take(10))
}
