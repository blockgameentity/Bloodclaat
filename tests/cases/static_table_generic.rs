//! A table of methods whose slots are copies of one const generic function, each with its own
//! address.
type Fn0 = extern "C" fn() -> usize;

struct Table([*const (); 3]);
unsafe impl Sync for Table {}

extern "C" fn missing<const KIND: usize, const SLOT: usize>() -> usize {
    KIND * 100 + SLOT
}

static TABLE: Table = Table([
    missing::<1, 0> as *const (),
    missing::<1, 1> as *const (),
    missing::<2, 2> as *const (),
]);

fn main() {
    let slots = (&raw const TABLE).cast::<*const ()>();
    for i in 0..3 {
        let f: Fn0 = unsafe { std::mem::transmute(slots.add(i).read()) };
        println!("{}", f());
    }
}
