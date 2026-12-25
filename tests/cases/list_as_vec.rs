//! glib's conversion of a C list to a `Vec`: a block over every `T`, raw pointers as implementers, and a
//! copy of `from_full<P, T>` that needs the trait's own argument as well as `T`.
use std::ffi::c_void;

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

#[repr(C)]
struct Node {
    data: *mut c_void,
    next: *mut Node,
}

#[repr(C)]
struct RawWidget {
    id: u32,
}

trait PtrDefault {
    type Raw: Ptr;
}

trait FromFull<P: Ptr>: Sized {
    unsafe fn from_full(p: P) -> Self;
}

unsafe fn from_full<P: Ptr, T: FromFull<P>>(p: P) -> T {
    FromFull::from_full(p)
}

trait ContainerAsVec<P: Ptr>: Sized {
    unsafe fn full_num(ptr: P, num: usize) -> Vec<Self>;
}

impl<T> ContainerAsVec<*mut Node> for T
where
    T: PtrDefault + FromFull<<T as PtrDefault>::Raw>,
{
    unsafe fn full_num(mut ptr: *mut Node, num: usize) -> Vec<T> {
        if num == 0 || ptr.is_null() {
            return Vec::new();
        }
        let mut res = Vec::with_capacity(num);
        for _ in 0..num {
            if ptr.is_null() {
                break;
            }
            let item: <T as PtrDefault>::Raw = Ptr::from((*ptr).data);
            if !item.absent() {
                res.push(from_full(item));
            }
            ptr = (*ptr).next;
        }
        res
    }
}

struct Widget(u32);

impl PtrDefault for Widget {
    type Raw = *mut RawWidget;
}

impl FromFull<*mut RawWidget> for Widget {
    unsafe fn from_full(p: *mut RawWidget) -> Widget {
        Widget((*p).id)
    }
}

unsafe extern "C" {
    fn malloc(n: usize) -> *mut c_void;
}

unsafe fn widget(id: u32) -> *mut c_void {
    let p = malloc(std::mem::size_of::<RawWidget>()) as *mut RawWidget;
    (*p).id = id;
    p as *mut c_void
}

unsafe fn node(data: *mut c_void, next: *mut Node) -> *mut Node {
    let p = malloc(std::mem::size_of::<Node>()) as *mut Node;
    (*p).data = data;
    (*p).next = next;
    p
}

unsafe fn every<T: ContainerAsVec<*mut Node>>(p: *mut Node, num: usize) -> Vec<T> {
    ContainerAsVec::full_num(p, num)
}

pub fn run() -> String {
    let list = unsafe { node(widget(3), node(widget(5), std::ptr::null_mut())) };
    let all: Vec<Widget> = unsafe { every(list, 2) };
    let mut out = String::new();
    for w in all {
        out += &format!("{} ", w.0);
    }
    out
}
