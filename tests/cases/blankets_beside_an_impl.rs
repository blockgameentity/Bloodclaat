//! An impl written for one type beside blankets of the same trait in another module, all for
//! pointers Blood has as one: their methods are functions, and the empty `impl` they leave is one.
mod held {
    pub struct List(pub u32);
    pub struct Array(pub u64);

    pub trait FromHeld<E, P>: Sized {
        unsafe fn first(p: P) -> u32;
    }

    pub trait Raw<R> {
        fn raw(r: R) -> R;
    }

    pub trait Flat: Copy {
        type Item;
        fn flat(self) -> u32;
    }

    impl<T> FromHeld<*mut u8, *mut List> for T
    where
        T: Flat + Raw<<T as Flat>::Item>,
    {
        unsafe fn first(p: *mut List) -> u32 {
            unsafe { (*p).0 }
        }
    }

    pub unsafe fn listed<T: FromHeld<*mut u8, *mut List>>(p: *mut List) -> u32 {
        unsafe { T::first(p) }
    }
}

mod kinds {
    use super::held::{Flat, FromHeld, Raw};

    #[derive(Clone, Copy)]
    pub struct One(pub u32);

    pub struct Other(pub u32);

    impl Raw<u8> for One {
        fn raw(r: u8) -> u8 {
            r
        }
    }

    impl Flat for One {
        type Item = u8;
        fn flat(self) -> u32 {
            self.0
        }
    }

    impl FromHeld<*mut u8, *mut Other> for One {
        unsafe fn first(p: *mut Other) -> u32 {
            unsafe { (*p).0 + 1 }
        }
    }

    pub unsafe fn othered<T: FromHeld<*mut u8, *mut Other>>(p: *mut Other) -> u32 {
        unsafe { T::first(p) }
    }
}

unsafe extern "C" {
    fn malloc(n: usize) -> *mut u8;
    fn free(p: *mut u8);
}

pub fn run() -> String {
    use held::Flat;
    unsafe {
        let l = malloc(8) as *mut held::List;
        let o = malloc(8) as *mut kinds::Other;
        l.write(held::List(3));
        o.write(kinds::Other(5));
        let x = held::listed::<kinds::One>(l);
        let y = kinds::othered::<kinds::One>(o);
        free(l as *mut u8);
        free(o as *mut u8);
        format!("{x} {y} {}", kinds::One(2).flat())
    }
}
