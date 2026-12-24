//! Impl blocks that a macro writes for each wrapper and that differ only in a pointer's mutability, in the
//! type of a trait's argument, or in nothing their signatures say, as `glib::wrapper!` writes them.

trait FromPtr<P> {
    fn from_ptr(ptr: P) -> Self;
}

trait IntoPtr<P> {
    fn into_ptr(self) -> P;
}

trait Slices<'a, P> {
    fn count(of: &'a [Self]) -> usize
    where
        Self: Sized;
    fn first(of: &'a [Self]) -> P
    where
        Self: Sized;
}

trait Named {
    fn kind() -> u32;
    fn make() -> fn() -> Self;
}

mod ffi {
    pub struct Button;
    pub struct Label;
    pub fn button_type() -> u32 {
        11
    }
    pub fn label_type() -> u32 {
        22
    }
}

macro_rules! wrapper {
    ($name:ident, $ffi:ty, $get:expr) => {
        struct $name {
            at: usize,
        }

        impl FromPtr<*mut $ffi> for $name {
            fn from_ptr(ptr: *mut $ffi) -> Self {
                $name { at: ptr as usize + 1 }
            }
        }

        impl FromPtr<*const $ffi> for $name {
            fn from_ptr(ptr: *const $ffi) -> Self {
                $name { at: ptr as usize + 2 }
            }
        }

        impl IntoPtr<*mut $ffi> for $name {
            fn into_ptr(self) -> *mut $ffi {
                (self.at + 3) as *mut $ffi
            }
        }

        impl IntoPtr<*const $ffi> for $name {
            fn into_ptr(self) -> *const $ffi {
                (self.at + 4) as *const $ffi
            }
        }

        impl<'a> Slices<'a, *mut *mut $ffi> for $name {
            fn count(of: &'a [Self]) -> usize {
                of.len() + 5
            }
            fn first(of: &'a [Self]) -> *mut *mut $ffi {
                (of[0].at + 6) as *mut *mut $ffi
            }
        }

        impl<'a> Slices<'a, *const *mut $ffi> for $name {
            fn count(of: &'a [Self]) -> usize {
                of.len() + 7
            }
            fn first(of: &'a [Self]) -> *const *mut $ffi {
                (of[0].at + 8) as *const *mut $ffi
            }
        }

        impl Named for $name {
            fn kind() -> u32 {
                $get
            }
            fn make() -> fn() -> Self {
                || $name { at: std::mem::size_of::<$name>() }
            }
        }
    };
}

wrapper!(Button, ffi::Button, ffi::button_type());
wrapper!(Label, ffi::Label, ffi::label_type());

fn show<T>(ffi_at: usize) -> String
where
    T: Named,
{
    format!("{} {ffi_at}", T::kind())
}

pub fn run() -> String {
    let nil = std::ptr::null_mut::<ffi::Button>();
    let a = <Button as FromPtr<*mut ffi::Button>>::from_ptr(nil);
    let b = <Button as FromPtr<*const ffi::Button>>::from_ptr(std::ptr::null());
    let into: *mut ffi::Button = a.into_ptr();
    let into_const: *const ffi::Button = b.into_ptr();
    let list = [Button { at: 100 }];
    let counts = (
        <Button as Slices<*mut *mut ffi::Button>>::count(&list),
        <Button as Slices<*const *mut ffi::Button>>::count(&list),
    );
    let first: *mut *mut ffi::Button = Slices::first(&list);
    let other: *const *mut ffi::Button = Slices::first(&list);
    let label = <Label as FromPtr<*const ffi::Label>>::from_ptr(std::ptr::null());
    let made = (<Button as Named>::make()(), <Label as Named>::make()());
    format!(
        "{} {} {counts:?} {} {} {} {} {} {} {}\n",
        into as usize,
        into_const as usize,
        first as usize,
        other as usize,
        label.at,
        made.0.at,
        made.1.at,
        show::<Button>(1),
        show::<Label>(2),
    )
}
