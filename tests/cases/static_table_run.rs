//! Tables of methods whose slots `const fn`s and a `while` loop fill: holes are copies of
//! `missing::<KIND, SLOT>`, two tables share functions, every slot is called through its address,
//! and the program reads a slot itself.
type Method = extern "C" fn() -> usize;

struct Table<const N: usize>([*const (); N]);
unsafe impl<const N: usize> Sync for Table<N> {}

extern "C" fn missing<const KIND: usize, const SLOT: usize>() -> usize {
    1000 + KIND * 100 + SLOT
}

macro_rules! missing {
    ($kind:ident; $($slot:literal)*) => { [$(missing::<$kind, $slot> as *const ()),*] };
}

const fn missing_table<const KIND: usize, const N: usize>() -> [*const (); N] {
    let all = missing!(KIND; 0 1 2 3 4 5 6 7);
    assert!(N <= all.len());
    let mut table = [std::ptr::null(); N];
    let mut i = 0;
    while i < N {
        table[i] = all[i];
        i += 1;
    }
    table
}

extern "C" fn query() -> usize {
    1
}

extern "C" fn name() -> usize {
    2
}

extern "C" fn own() -> usize {
    3
}

const fn object<const N: usize>(mut f: [*const (); N]) -> [*const (); N] {
    f[1] = name as *const ();
    f[N - 1] = query as *const ();
    f
}

static FIRST: Table<6> = {
    let mut f = object(missing_table::<1, 6>());
    f[0] = query as *const ();
    f[2 * 2] = own as *const ();
    Table(f)
};

static SECOND: Table<4> = {
    let mut f = missing_table::<2, 4>();
    f[2] = own as *const ();
    Table(f)
};

fn call(slot: *const ()) -> usize {
    let method: Method = unsafe { std::mem::transmute(slot) };
    method()
}

fn main() {
    let first = (&raw const FIRST).cast::<*const ()>();
    for i in 0..6 {
        print!("{} ", call(unsafe { first.add(i).read() }));
    }
    println!();
    let second = (&raw const SECOND).cast::<*const ()>();
    for i in 0..4 {
        print!("{} ", call(unsafe { second.add(i).read() }));
    }
    println!();
    println!("{} {}", call(FIRST.0[0]), call(SECOND.0[3]));
    println!("{} {}", FIRST.0[4] == SECOND.0[2], FIRST.0[2] == SECOND.0[1]);
}
