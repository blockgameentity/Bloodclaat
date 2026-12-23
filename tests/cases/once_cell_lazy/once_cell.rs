pub mod sync {
    pub struct Lazy<T, F = fn() -> T> {
        cell: std::sync::OnceLock<T>,
        init: F,
    }

    impl<T, F> Lazy<T, F> {
        pub const fn new(init: F) -> Lazy<T, F> {
            Lazy { cell: std::sync::OnceLock::new(), init }
        }
    }

    impl<T, F: Fn() -> T> std::ops::Deref for Lazy<T, F> {
        type Target = T;
        fn deref(&self) -> &T {
            self.cell.get_or_init(|| (self.init)())
        }
    }
}

pub fn run() -> String {
    String::new()
}
