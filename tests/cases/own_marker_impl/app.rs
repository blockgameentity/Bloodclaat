//! What a derive writes for a type of the program. The runtime stands in for the crate of the
//! trait, so the method is not written: a gap, and the program's count keeps it.
//@ gap: written by hand

pub struct Header;

const _: () = {
    impl zerocopy::Marked for Header {
        fn only_a_derive_writes_this() {}
    }
};

pub fn run() -> String {
    "4".to_string()
}
