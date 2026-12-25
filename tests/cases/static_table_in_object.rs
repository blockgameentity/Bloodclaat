//! Objects made while the program runs whose first field is `&'static Table<N>`: the table is one
//! static of method addresses, and the object's address is what is called through.
struct Table<const N: usize>([*const (); N]);
unsafe impl<const N: usize> Sync for Table<N> {}

#[repr(C)]
struct Object {
    vtable: &'static Table<2>,
    base: u32,
}

extern "C" fn base(this: *const Object) -> u32 {
    unsafe { (*this).base }
}

extern "C" fn twice(this: *const Object) -> u32 {
    unsafe { (*this).base * 2 }
}

static METHODS: Table<2> = Table([base as *const (), twice as *const ()]);

impl Object {
    fn new(base: u32) -> Object {
        Object { vtable: &METHODS, base }
    }
}

fn call(this: *const Object, slot: usize) -> u32 {
    let table = unsafe { this.cast::<*const *const ()>().read() };
    let method: extern "C" fn(*const Object) -> u32 = unsafe { std::mem::transmute(table.add(slot).read()) };
    method(this)
}

fn main() {
    let objects = [Box::into_raw(Box::new(Object::new(3))), Box::into_raw(Box::new(Object::new(10)))];
    for this in objects {
        println!("{} {}", call(this, 0), call(this, 1));
    }
    let first = unsafe { (*objects[0]).base };
    println!("{first} {}", unsafe { (*objects[1]).base });
    for this in objects {
        unsafe { drop(Box::from_raw(this)) };
    }
}
