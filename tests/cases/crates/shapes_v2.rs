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
