//@ gap: it is not a plain `repr(C)` struct
// An object whose first word is read as a table, with a field that would lie before it.
#[repr(C)]
pub struct Table(pub [*const (); 1]);
unsafe impl Sync for Table {}
#[repr(C, align(16))]
#[derive(Clone, Copy)]
struct Wide([f32; 4]);
struct Object { table: &'static Table, wide: Wide }
extern "C" fn first(this: *mut Object) -> i32 { unsafe { (*this).wide.0[0] as i32 } }
static TABLE: Table = Table([first as *const ()]);

fn main() {
    let object = Box::into_raw(Box::new(Object { table: &TABLE, wide: Wide([3.0; 4]) }));
    let table = unsafe { (*object).table };
    let call = unsafe { std::mem::transmute::<*const (), extern "C" fn(*mut Object) -> i32>(table.0[0]) };
    println!("{}", call(object));
}
