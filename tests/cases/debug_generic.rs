// A derived Debug of a generic struct given an array, as bindgen's bitfield units are.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Unit<Storage> {
    storage: Storage,
}

#[derive(Copy, Clone, Debug)]
struct Flags {
    bits: Unit<[u8; 2]>,
    pad: u16,
}

#[derive(Debug)]
struct Pair<A, B>(A, B);

fn main() {
    let f = Flags { bits: Unit { storage: [1, 2] }, pad: 3 };
    println!("{:?}", f);
    println!("{:#?}", f);
    println!("{:?}", Pair(1u8, "x"));
}
