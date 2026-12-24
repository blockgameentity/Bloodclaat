// The address of the elements of a table a parameter refers to for good, kept in what outlives the
// call.
#[repr(transparent)]
struct Table<const N: usize>(pub [u32; N]);
unsafe impl<const N: usize> Sync for Table<N> {}

#[repr(C)]
struct Object {
    functions: *const u32,
}

static TABLE: Table<2> = Table([11, 22]);

impl Object {
    fn new<const N: usize>(table: &'static Table<N>) -> Self {
        Object { functions: table.0.as_ptr() }
    }
}

fn main() {
    let object = Object::new(&TABLE);
    let junk = vec![0usize; 4];
    unsafe { println!("{} {} {}", *object.functions, *object.functions.add(1), junk.len()) };
}
