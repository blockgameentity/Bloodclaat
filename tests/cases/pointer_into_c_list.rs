//! A pointer into a slice that `from_raw_parts` makes leads to the memory itself, which a copy of the list is not: a gap.
//@ gap: by_cast: slice::from_raw_parts of pointer_into_c_list::Pair
//@ gap: in_struct: slice::from_raw_parts of pointer_into_c_list::Pair
//@ gap: whole: address of a list's elements
//@ gap: through: slice::from_raw_parts of pointer_into_c_list::Pair
//@ gap: number: expression: RawBorrow
#[repr(C)]
#[derive(Clone, Copy)]
struct Pair {
    a: u32,
    b: u32,
}

struct Found {
    at: *const Pair,
}

unsafe fn by_cast(all: *const Pair, n: usize) -> *const Pair {
    let list = unsafe { std::slice::from_raw_parts(all, n) };
    &list[1] as *const Pair
}

unsafe fn in_struct(all: *const Pair, n: usize) -> Found {
    let list = unsafe { std::slice::from_raw_parts(all, n) };
    Found { at: &list[1] }
}

unsafe fn whole(all: *const Pair, n: usize) -> *const Pair {
    unsafe { std::slice::from_raw_parts(all, n) }.as_ptr()
}

fn second(list: &[Pair]) -> *const Pair {
    &list[1]
}

unsafe fn through(all: *const Pair, n: usize) -> *const Pair {
    second(unsafe { std::slice::from_raw_parts(all, n) })
}

unsafe fn number(all: *const Pair, n: usize) -> usize {
    let list = unsafe { std::slice::from_raw_parts(all, n) };
    &list[1].b as *const u32 as usize
}

fn main() {
    let layout = std::alloc::Layout::array::<Pair>(3).unwrap();
    unsafe {
        let at = std::alloc::alloc_zeroed(layout) as *mut Pair;
        at.add(1).write(Pair { a: 3, b: 4 });
        println!("{}", by_cast(at, 3) == at.add(1));
        println!("{}", in_struct(at, 3).at == at.add(1));
        println!("{}", whole(at, 3) == at);
        println!("{}", through(at, 3) == at.add(1));
        println!("{}", number(at, 3) - at as usize);
        println!("{}", (*by_cast(at, 3)).a);
    }
}
