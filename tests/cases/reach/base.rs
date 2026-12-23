use std::any::TypeId;
use std::fmt;

pub trait Speak {
    fn speak(&self) -> String;
    fn twice(&self) -> String {
        self.speak().repeat(2)
    }
}

pub trait Measure {
    fn measure(&self) -> u32;
}

/// Nothing names this trait, so its `impl`s are left out, gaps and all.
pub trait Unused {
    fn unused(&self) -> bool;
}

/// Spoken only through `dyn`.
pub struct Dog;

impl Speak for Dog {
    fn speak(&self) -> String {
        sound("woof")
    }
}

impl Unused for Dog {
    fn unused(&self) -> bool {
        TypeId::of::<u32>() == TypeId::of::<u8>()
    }
}

fn sound(s: &str) -> String {
    s.to_uppercase()
}

/// Reached only by a format.
pub struct Tag(pub u32);

impl fmt::Display for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "tag {}", digits(self.0))
    }
}

fn digits(n: u32) -> u32 {
    n * 11
}

/// Reached only by its end.
pub struct Guard(pub u32);

impl Drop for Guard {
    fn drop(&mut self) {
        println!("{}", farewell(self.0));
    }
}

fn farewell(n: u32) -> String {
    format!("bye {n}")
}

/// Reached only through a bound.
pub struct Rod(pub u32);

impl Measure for Rod {
    fn measure(&self) -> u32 {
        self.0 + 1
    }
}

pub fn total<T: Measure>(all: &[T]) -> u32 {
    all.iter().map(|x| x.measure()).sum()
}

/// Nothing calls this.
pub fn never() -> bool {
    TypeId::of::<u64>() == TypeId::of::<i8>()
}

pub struct Spare;

impl Spare {
    pub fn never(&self) -> bool {
        TypeId::of::<u16>() == TypeId::of::<i16>()
    }
}
