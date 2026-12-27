pub mod lazy {
    use std::cell::Cell;
    use std::mem::MaybeUninit;
    use std::sync::Once;

    pub struct Lazy<T: Sync>(Cell<MaybeUninit<T>>, Once);

    impl<T: Sync> Lazy<T> {
        pub const INIT: Self = Lazy(Cell::new(MaybeUninit::uninit()), Once::new());

        #[inline(always)]
        pub fn get<F>(&'static self, f: F) -> &T
        where
            F: FnOnce() -> T,
        {
            self.1.call_once(|| {
                self.0.set(MaybeUninit::new(f()));
            });
            unsafe { &*(*self.0.as_ptr()).as_ptr() }
        }
    }

    unsafe impl<T: Sync> Sync for Lazy<T> {}
}
