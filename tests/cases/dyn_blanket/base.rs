use std::fmt;
use std::marker::PhantomData;

pub trait Visitor {
    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result;
}

/// Everything that visits can say what it expected, as in serde.
pub trait Expected {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result;
}

impl<T> Expected for T
where
    T: Visitor,
{
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        self.expecting(formatter)
    }
}

impl fmt::Display for dyn Expected + '_ {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        Expected::fmt(self, formatter)
    }
}

/// The blanket's method, called on a type it covers.
pub fn direct(of: &Count) -> String {
    struct Shown<'a>(&'a Count);
    impl fmt::Display for Shown<'_> {
        fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            Expected::fmt(self.0, formatter)
        }
    }
    format!("{}", Shown(of))
}

pub fn invalid(exp: &dyn Expected) -> String {
    format!("invalid type, expected {exp}")
}

pub struct ArrayVisitor<A> {
    pub marker: PhantomData<A>,
}

impl<T> Visitor for ArrayVisitor<[T; 0]> {
    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("an empty array")
    }
}

impl<T> Visitor for ArrayVisitor<[T; 2]> {
    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("an array of length 2")
    }
}

impl<T> ArrayVisitor<[T; 2]> {
    pub fn refuse(&self) -> String {
        invalid(self)
    }
}

pub struct Count(pub u32);

impl Visitor for Count {
    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        write!(formatter, "a count below {}", self.0)
    }
}
