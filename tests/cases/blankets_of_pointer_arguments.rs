//! Blankets of one trait that differ in what a pointer argument points at, as glib's from containers:
//! Blood has one pointer type, so their `impl` heads are one, and their methods, which need effects,
//! are functions of their own.
struct List(u32);
struct Array(u64);

trait FromHeld<E, P>: Sized {
    unsafe fn first(p: P) -> u32;
}

trait Held<R> {
    fn held(r: R) -> R;
}

trait Flat: Copy {
    type Raw;
    fn flat(self) -> u32;
}

#[derive(Clone, Copy)]
struct One(u32);

impl Held<u8> for One {
    fn held(r: u8) -> u8 {
        r
    }
}

impl Flat for One {
    type Raw = u8;
    fn flat(self) -> u32 {
        self.0
    }
}

impl<T> FromHeld<*mut u8, *mut List> for T
where
    T: Flat + Held<<T as Flat>::Raw>,
{
    unsafe fn first(p: *mut List) -> u32 {
        unsafe { (*p).0 }
    }
}

impl<T> FromHeld<*mut u8, *mut Array> for T
where
    T: Flat + Held<<T as Flat>::Raw>,
{
    unsafe fn first(p: *mut Array) -> u32 {
        unsafe { (*p).0 as u32 + 1 }
    }
}

impl FromHeld<u32, u32> for One {
    unsafe fn first(p: u32) -> u32 {
        p + 2
    }
}

unsafe fn listed<T: FromHeld<*mut u8, *mut List>>(p: *mut List) -> u32 {
    unsafe { T::first(p) }
}

unsafe fn arrayed<T: FromHeld<*mut u8, *mut Array>>(p: *mut Array) -> u32 {
    unsafe { T::first(p) }
}

unsafe extern "C" {
    fn malloc(n: usize) -> *mut u8;
    fn free(p: *mut u8);
}

pub fn run() -> String {
    unsafe {
        let l = malloc(8) as *mut List;
        let a = malloc(8) as *mut Array;
        l.write(List(3));
        a.write(Array(5));
        let x = listed::<One>(l);
        let y = arrayed::<One>(a);
        free(l as *mut u8);
        free(a as *mut u8);
        let z = <One as FromHeld<u32, u32>>::first(7);
        format!("{x} {y} {z} {}", One(2).flat())
    }
}
