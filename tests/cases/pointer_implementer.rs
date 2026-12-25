//! A trait with generic methods implemented for raw pointers, called through a bound, as glib's `Ptr`.
trait Ptr: Copy + 'static {
    fn absent(&self) -> bool;
    fn from<X>(ptr: *mut X) -> Self;
    fn to<X>(self) -> *mut X;
}

impl<T: 'static> Ptr for *const T {
    fn absent(&self) -> bool {
        (*self).is_null()
    }
    fn from<X>(ptr: *mut X) -> *const T {
        ptr as *const T
    }
    fn to<X>(self) -> *mut X {
        self as *mut X
    }
}

impl<T: 'static> Ptr for *mut T {
    fn absent(&self) -> bool {
        (*self).is_null()
    }
    fn from<X>(ptr: *mut X) -> *mut T {
        ptr as *mut T
    }
    fn to<X>(self) -> *mut X {
        self as *mut X
    }
}

fn through<P: Ptr>(raw: *mut u32) -> (bool, u32) {
    let p: P = Ptr::from(raw);
    let back: *mut u32 = Ptr::to(p);
    let read = if p.absent() { 0 } else { unsafe { *back } };
    (p.absent(), read)
}

fn untyped<P: Ptr>(p: P) -> bool {
    let v: *mut std::ffi::c_void = Ptr::to(p);
    v.is_null()
}

fn both(raw: *mut u32) -> bool {
    let c = <*const u32 as Ptr>::from(raw);
    let m = <*mut u32 as Ptr>::from(raw);
    let back: *mut u32 = Ptr::to(m);
    c.absent() == back.is_null()
}

pub fn run() -> String {
    let mut n = 7u32;
    let a = through::<*const u8>(&mut n);
    let b = through::<*mut u64>(&mut n);
    let c = through::<*mut u32>(std::ptr::null_mut());
    let d = through::<*const u32>(&mut n);
    format!("{a:?} {b:?} {c:?} {d:?} {} {}", both(&mut n), untyped(&mut n as *mut u32))
}
