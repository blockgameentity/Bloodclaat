//! The address of an immutable static tells it from every other, wherever it is taken.

static FIRST: u8 = 0;
static SECOND: u8 = 0;
static SEVEN: u32 = 7;
static PAIR: [u16; 2] = [3, 4];

fn first() -> *const u8 {
    &raw const FIRST
}

fn second() -> *const u8 {
    &SECOND as *const u8
}

fn who(identity: *const u8) -> &'static str {
    if identity == &raw const FIRST {
        "first"
    } else if identity == &raw const SECOND {
        "second"
    } else {
        "nobody"
    }
}

fn main() {
    println!("{} {}", who(first()), who(second()));
    println!("{}", first() == second());
    let seven = &raw const SEVEN;
    // SAFETY: the address of a static.
    println!("{} {}", unsafe { *seven }, SEVEN);
    let pair: *const u16 = (&raw const PAIR).cast();
    // SAFETY: the second element of two.
    println!("{}", unsafe { *pair.add(1) } + PAIR[0]);
}
