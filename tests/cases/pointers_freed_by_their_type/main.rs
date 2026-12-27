// Generic owners of a pointer whose `drop` calls what the pointer's type says, each with a function of C of its own:
// aws-lc-rs' `ManagedPointer<*mut T>` and `DetachablePointer<*mut T>`.
use std::marker::PhantomData;
use std::sync::atomic::{AtomicU64, Ordering};
use sys::{GROUP, GROUP_free, GROUP_new, KEY, KEY_free, KEY_new};

static FREED: AtomicU64 = AtomicU64::new(0);

fn note(n: u64) {
    FREED.store(FREED.load(Ordering::Relaxed) * 10 + n, Ordering::Relaxed);
}

trait Pointer {
    type T;
    fn free(&mut self);
    fn as_const_ptr(&self) -> *const Self::T;
}

macro_rules! create_pointer {
    ($ty:ty, $free:path, $n:expr) => {
        impl Pointer for *mut $ty {
            type T = $ty;
            fn free(&mut self) {
                unsafe {
                    let ptr = *self;
                    $free(ptr.cast());
                }
                note($n);
            }
            fn as_const_ptr(&self) -> *const Self::T {
                self.cast()
            }
        }
    };
}

create_pointer!(KEY, KEY_free, 1);
create_pointer!(GROUP, GROUP_free, 2);

struct ConstPointer<'a, T> {
    ptr: *const T,
    _lifetime: PhantomData<&'a T>,
}

impl<T> ConstPointer<'_, T> {
    fn is_null(&self) -> bool {
        self.ptr.is_null()
    }
}

struct Managed<P: Pointer> {
    pointer: P,
}

impl<P: Pointer> Managed<P> {
    fn as_const(&self) -> ConstPointer<'_, P::T> {
        ConstPointer { ptr: self.pointer.as_const_ptr(), _lifetime: PhantomData }
    }
}

impl<P: Pointer> Drop for Managed<P> {
    fn drop(&mut self) {
        self.pointer.free();
    }
}

struct Detachable<P: Pointer> {
    pointer: Option<P>,
}

impl<P: Pointer> Detachable<P> {
    fn detach(mut self) -> P {
        self.pointer.take().unwrap()
    }
}

impl<P: Pointer> Drop for Detachable<P> {
    fn drop(&mut self) {
        if let Some(mut pointer) = self.pointer.take() {
            pointer.free();
        }
    }
}

struct Signer {
    key: Managed<*mut KEY>,
    group: Managed<*mut GROUP>,
}

fn freed() -> u64 {
    FREED.swap(0, Ordering::Relaxed)
}

pub fn run() -> String {
    let mut out = String::new();
    {
        let key: Managed<*mut KEY> = Managed { pointer: unsafe { KEY_new(1, 8) } };
        out += &format!("{}\n", key.as_const().is_null());
    }
    out += &format!("{}\n", freed());
    {
        let held = Detachable { pointer: Some(unsafe { GROUP_new(1, 8) }) };
        let _left = Detachable { pointer: Some(unsafe { KEY_new(1, 8) }) };
        let signer = Signer { key: Managed { pointer: unsafe { KEY_new(1, 8) } }, group: Managed { pointer: held.detach() } };
        out += &format!("{} {}\n", signer.key.as_const().is_null(), signer.group.as_const().is_null());
    }
    out += &format!("{}\n", freed());
    out
}
