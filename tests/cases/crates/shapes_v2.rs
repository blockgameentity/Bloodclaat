#[macro_use]
mod macros;

/// Named like the standard library's crate.
pub mod alloc {
    #[derive(Clone, Copy)]
    pub struct Global {
        pub used: i32,
    }

    pub fn take(g: Global) -> i32 {
        g.used + 1
    }
}

mod inner {
    pub mod point {
        /// Reached from outside as `shapes::Point` and `shapes::parts::Point`.
        #[derive(Clone, Copy)]
        pub struct Point {
            pub x: i32,
            pub y: i32,
        }

        impl Point {
            pub const UNIT: i32 = 7;

            pub fn new(x: i32, y: i32) -> Point {
                Point { x, y }
            }

            doubled!(twice_x, x);
            doubled!(twice_y, y);

            pub fn sum(&self) -> i32 {
                self.x + self.y
            }
        }

        impl From<u8> for Point {
            fn from(v: u8) -> Point {
                Point::new(v as i32, 100)
            }
        }

        #[derive(Clone, Copy)]
        pub enum Kind {
            Flat,
            Round { radius: i32 },
        }
    }
}

pub use inner::point::{Kind, Point};

pub mod parts {
    pub use crate::inner::point::*;
}

pub const SIDES: u32 = 4;

pub type Pair = (Point, Point);

pub fn name() -> u32 {
    2
}
