// The address of a constant declared in an `impl` of a generic type, whose path has a `{impl#N}`.
struct Table<T>(std::marker::PhantomData<T>);

impl<T> Table<T> {
    const EMPTY: [u32; 2] = [3, 4];

    fn start() -> *const u32 {
        Self::EMPTY.as_ptr()
    }
}

fn main() {
    let p = Table::<u8>::start();
    unsafe { println!("{} {}", *p, *p.add(1)) };
}
