// A function beside a module of its name, as jiff's `civil::datetime`, called only by the constants in
// that module: they are not declared inside the function.
pub mod civil {
    pub mod datetime {
        pub struct DateTime(pub u32);

        impl DateTime {
            pub const MIN: DateTime = super::datetime(1);
            pub const MAX: DateTime = super::datetime(9999);
        }
    }

    pub const fn datetime(n: u32) -> datetime::DateTime {
        datetime::DateTime(n)
    }
}
