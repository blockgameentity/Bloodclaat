//! Tables that a `match` in a `const fn` fills: the translator does not run `match`, so where C
//! would have to hold one, it names that rather than guess at the slots.
//@ gap: the address of a table whose initialiser has a `match`
//@ gap: static of this type: its initialiser has a `match`
type Method = extern "C" fn() -> usize;

struct Table([*const (); 2]);
unsafe impl Sync for Table {}

extern "C" fn one() -> usize {
    1
}

extern "C" fn two() -> usize {
    2
}

const fn pick(n: usize) -> *const () {
    match n {
        0 => one as *const (),
        _ => two as *const (),
    }
}

const fn picked() -> Table {
    let mut f = [std::ptr::null(); 2];
    f[0] = pick(0);
    f[1] = pick(1);
    Table(f)
}

static mut CHANGED: Table = picked();

fn call(slot: *const ()) -> usize {
    let method: Method = unsafe { std::mem::transmute(slot) };
    method()
}

fn main() {
    let first = (&raw const CHANGED).cast::<*const ()>();
    println!("{}", call(unsafe { first.add(1).read() }));
    println!("{}", call(unsafe { CHANGED.0[0] }));
}
