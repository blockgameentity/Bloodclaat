// The address of a table a function answers as `&'static`: it outlives every caller, and asking
// again gives the same one.
use std::sync::OnceLock;

fn table() -> &'static [u16; 5] {
    static TABLE: OnceLock<[u16; 5]> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = [0u16; 5];
        for (i, slot) in table.iter_mut().enumerate() {
            *slot = i as u16 * 3;
        }
        table
    })
}

fn pointer() -> *const u16 {
    table().as_ptr()
}

fn main() {
    let first = pointer();
    let junk = vec![9u16; 5];
    let again = pointer();
    unsafe { println!("{} {} {} {}", *first.add(2), *again.add(4), first == again, junk.len()) };
}
