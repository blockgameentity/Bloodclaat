mod sealed {
    pub trait Integer: Copy {}
    impl Integer for u8 {}
    impl Integer for i16 {}

    pub trait WidenTarget<T> {
        fn widened(self) -> T;
    }
}

use sealed::{Integer, WidenTarget};

impl WidenTarget<u16> for u8 {
    fn widened(self) -> u16 {
        self as u16
    }
}
impl WidenTarget<u32> for u8 {
    fn widened(self) -> u32 {
        self as u32 + 1
    }
}
impl WidenTarget<i64> for i16 {
    fn widened(self) -> i64 {
        self as i64
    }
}

trait Widen: Integer {
    fn widen<U>(self) -> U
    where
        Self: WidenTarget<U>;
}

impl<T: Integer> Widen for T {
    fn widen<U>(self) -> U
    where
        T: WidenTarget<U>,
    {
        WidenTarget::widened(self)
    }
}

fn main() {
    let a = 7u8.widen::<u16>();
    let b: u32 = 7u8.widen();
    let c = (-3i16).widen::<i64>();
    println!("{a} {b} {c}");
}
