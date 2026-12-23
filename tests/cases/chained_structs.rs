//! A trait's default method that links structs by reading both as the header they begin with.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Base {
    pub kind: u32,
    pub next: *mut Base,
}

pub unsafe trait Tagged<'a>: Sized {
    const KIND: u32;

    fn push<'b: 'a, T: Tagged<'b>>(mut self, next: &'a mut T) -> Self {
        let slf = unsafe { &mut *<*mut _>::cast::<Base>(&mut self) };
        let next = unsafe { &mut *<*mut T>::cast::<Base>(next) };
        next.next = slf.next;
        slf.next = next;
        self
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Root {
    pub kind: u32,
    pub next: *mut Base,
}
unsafe impl<'a> Tagged<'a> for Root {
    const KIND: u32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Extra {
    pub kind: u32,
    pub next: *mut Base,
    pub value: u64,
}
unsafe impl<'a> Tagged<'a> for Extra {
    const KIND: u32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct More {
    pub kind: u32,
    pub next: *mut Base,
    pub value: u32,
}
unsafe impl<'a> Tagged<'a> for More {
    const KIND: u32 = 3;
}

fn main() {
    let mut more = More { kind: <More as Tagged>::KIND, next: std::ptr::null_mut(), value: 9 };
    let mut extra = Extra { kind: <Extra as Tagged>::KIND, next: std::ptr::null_mut(), value: 7 };
    let root = Root { kind: <Root as Tagged>::KIND, next: std::ptr::null_mut() }.push(&mut extra).push(&mut more);
    let mut at = root.next;
    while !at.is_null() {
        // SAFETY: each link is a struct that is still here.
        let link = unsafe { *at };
        println!("{}", link.kind);
        at = link.next;
    }
    // SAFETY: the second link is the `Extra`.
    let second = unsafe { *((*root.next).next as *const Extra) };
    println!("{}", second.value);
}
