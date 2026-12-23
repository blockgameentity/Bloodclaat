/// Writes a method from a file the method does not belong to.
macro_rules! doubled {
    ($name:ident, $field:ident) => {
        pub fn $name(&self) -> i32 {
            self.$field * 2
        }
    };
}
