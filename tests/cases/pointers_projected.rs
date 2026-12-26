// Owned and lent pointers as aws-lc-rs keeps them: a trait over a pointer whose argument is the pointer, and a
// method of a type written per type that makes the same type for another.
use std::marker::PhantomData;

#[repr(C)]
#[derive(Debug)]
struct Key {
    group: *mut Group,
    id: i32,
}

#[repr(C)]
#[derive(Debug)]
struct Group {
    nid: i32,
}

trait IntoPointer<P> {
    fn into_pointer(self) -> Option<P>;
}

impl<T> IntoPointer<*mut T> for *mut T {
    fn into_pointer(self) -> Option<*mut T> {
        if self.is_null() { None } else { Some(self) }
    }
}

trait Pointer {
    type T;
    fn as_const_ptr(&self) -> *const Self::T;
}

impl Pointer for *mut Key {
    type T = Key;
    fn as_const_ptr(&self) -> *const Key {
        self.cast()
    }
}

impl Pointer for *mut Group {
    type T = Group;
    fn as_const_ptr(&self) -> *const Group {
        self.cast()
    }
}

struct Managed<P: Pointer> {
    pointer: P,
}

impl<'a, P: Pointer> From<&'a Managed<P>> for ConstPointer<'a, P::T> {
    fn from(of: &'a Managed<P>) -> ConstPointer<'a, P::T> {
        ConstPointer { ptr: of.pointer.as_const_ptr(), _lifetime: PhantomData }
    }
}

impl<P: Pointer> Managed<P> {
    fn as_const(&self) -> ConstPointer<'_, P::T> {
        self.into()
    }

    fn new<T: IntoPointer<P>>(value: T) -> Result<Self, ()> {
        if let Some(pointer) = value.into_pointer() { Ok(Self { pointer }) } else { Err(()) }
    }
}

#[derive(Debug)]
struct ConstPointer<'a, T> {
    ptr: *const T,
    _lifetime: PhantomData<&'a T>,
}

impl<T> ConstPointer<'_, T> {
    fn project<'a, C>(&'a self, f: unsafe fn(&'a Self) -> *const C) -> Result<ConstPointer<'a, C>, ()> {
        let ptr = unsafe { f(self) };
        if ptr.is_null() {
            return Err(());
        }
        Ok(ConstPointer { ptr, _lifetime: PhantomData })
    }

    fn as_const_ptr(&self) -> *const T {
        self.ptr
    }
}

impl ConstPointer<'_, Key> {
    fn id(&self) -> i32 {
        unsafe { (*self.ptr).id }
    }
}

impl ConstPointer<'_, Group> {
    fn id(&self) -> i32 {
        unsafe { (*self.ptr).nid }
    }
}

unsafe fn group_of(key: *const Key) -> *const Group {
    unsafe { (*key).group }
}

fn nid(key: &ConstPointer<Key>) -> Result<i32, String> {
    let group = key
        .project(|key| unsafe { group_of(key.as_const_ptr()) })
        .map_err(|()| format!("key {} has no group", key.id()))?;
    Ok(group.id())
}

fn main() {
    let group = Managed::new(Box::into_raw(Box::new(Group { nid: 415 }))).unwrap();
    let key = Managed::new(Box::into_raw(Box::new(Key { group: group.pointer, id: 7 }))).unwrap();
    let bare = Managed::new(Box::into_raw(Box::new(Key { group: std::ptr::null_mut(), id: 8 }))).unwrap();
    println!("{}", Managed::new(std::ptr::null_mut::<Key>()).is_err());
    println!("{:?}", nid(&key.as_const()));
    println!("{:?}", nid(&bare.as_const()));
    unsafe {
        drop(Box::from_raw(key.pointer));
        drop(Box::from_raw(bare.pointer));
        drop(Box::from_raw(group.pointer));
    }
}
