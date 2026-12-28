// The address of an item of a slice over C memory, by a cast and in a struct: it is that of the memory itself.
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

unsafe fn in_struct(all: *const Pair, n: usize, i: usize) -> Found {
    let list = unsafe { std::slice::from_raw_parts(all, n) };
    Found { at: &list[i] }
}

fn main() {
    let layout = std::alloc::Layout::array::<Pair>(3).unwrap();
    unsafe {
        let at = std::alloc::alloc_zeroed(layout) as *mut Pair;
        for i in 0..3 {
            at.add(i).write(Pair { a: i as u32 * 2 + 1, b: i as u32 * 2 + 2 });
        }
        println!("{}", by_cast(at, 3) == at.add(1).cast_const());
        for i in 0..3 {
            let found = in_struct(at, 3, i);
            println!("{} {}", found.at == at.add(i).cast_const(), (*found.at).b);
        }
        (*at.add(1)).a = 30;
        println!("{} {}", (*by_cast(at, 3)).a, (*in_struct(at, 3, 1).at).a);
        *(by_cast(at, 3).cast_mut()) = Pair { a: 7, b: 8 };
        println!("{} {}", (*at.add(1)).a, (*at.add(1)).b);
        std::alloc::dealloc(at as *mut u8, layout);
    }
}
