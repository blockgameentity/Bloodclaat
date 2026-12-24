//! A trait's generic default method hands the one reference to a C object to another wrapper: it is
//! given up once, neither twice nor never.

unsafe extern "C" {
    fn malloc(size: usize) -> *mut u32;
    fn free(at: *mut u32);
}

struct ObjectRef(*mut u32);

fn made(n: u32) -> ObjectRef {
    unsafe {
        let at = malloc(4);
        *at = n;
        ObjectRef(at)
    }
}

fn held(of: &ObjectRef) -> u32 {
    unsafe { *of.0 }
}

impl Drop for ObjectRef {
    fn drop(&mut self) {
        println!("unref {}", held(self));
        unsafe { free(self.0) }
    }
}

trait ObjectType: Sized {
    fn unsafe_from(of: ObjectRef) -> Self;
    fn into_ref(self) -> ObjectRef;
}

struct Widget {
    inner: ObjectRef,
}

struct Button {
    inner: ObjectRef,
}

impl ObjectType for Widget {
    fn unsafe_from(of: ObjectRef) -> Self {
        Widget { inner: of }
    }
    fn into_ref(self) -> ObjectRef {
        self.inner
    }
}

impl ObjectType for Button {
    fn unsafe_from(of: ObjectRef) -> Self {
        Button { inner: of }
    }
    fn into_ref(self) -> ObjectRef {
        self.inner
    }
}

trait Cast: ObjectType {
    fn upcast<T: ObjectType>(self) -> T {
        self.unsafe_cast()
    }

    fn unsafe_cast<T: ObjectType>(self) -> T {
        T::unsafe_from(self.into_ref())
    }
}

impl<O: ObjectType> Cast for O {}

fn used(n: u32, early: bool) -> Option<u32> {
    let button = Button { inner: made(n) };
    let widget: Widget = button.upcast();
    println!("cast {}", held(&widget.inner));
    if early {
        return None;
    }
    let back: Button = widget.unsafe_cast();
    println!("back {}", held(&back.inner));
    Some(held(&back.inner))
}

pub fn run() -> String {
    let a = used(1, false);
    let b = used(2, true);
    format!("{a:?} {b:?}")
}
