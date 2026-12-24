//! Trait impls that rustdoc's JSON leaves out: an external trait's for a type alias, and those
//! inside a body.

use shapes as sh;
use shapes as inner;
use shapes::Describe;

pub struct Row<T> {
    pub items: Vec<T>,
}

/// An alias of the crate's own type.
pub type Names = Row<String>;

impl Describe for Names {
    type Out = String;
    const SEP: char = '+';
    fn describe(&self) -> String {
        self.items.join(&Self::SEP.to_string())
    }
}

/// An alias of another crate's type, with a trait of this one.
pub type Duo = sh::Pair;

pub trait Total {
    fn total(&self) -> u32;
}

impl Total for Duo {
    fn total(&self) -> u32 {
        self.a + self.b
    }
}

pub struct Count(pub u32);

impl<'a> sh::Visitor for &'a Count {
    type Value = u32;
    fn visit(self, n: u32) -> u32 {
        self.0 * n
    }
}

/// The shape of serde's `deserialize`: a visitor declared in the body that uses it.
fn bumped(by: u32) -> u32 {
    struct Bump(u32);

    impl inner::Visitor for Bump {
        type Value = u32;
        const STEP: u32 = 10;
        fn visit(self, n: u32) -> u32 {
            n * Self::STEP + self.0
        }
    }

    sh::walk(Bump(by))
}

pub fn run() -> String {
    let names: Names = Row { items: vec!["a".to_string(), "b".to_string()] };
    let duo: Duo = sh::Pair { a: 2, b: 3 };
    format!("{} {} {} {}", sh::show(&names), duo.total(), bumped(1), names.describe())
}
