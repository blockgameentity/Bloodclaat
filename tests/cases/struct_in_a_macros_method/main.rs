// A block cipher as `cipher`'s macro writes it: the backend is a struct inside a method, and only
// its own method calls what encrypts. The program uses one way, or neither.
use modes::{Encrypt, Named, One};
use rounds::Rounds;

pub fn run() -> String {
    let cipher = Rounds::new(0x0123_4567_89ab_cdef);
    let block = cipher.encrypt_with_backend(One(*b"eightby."));
    format!("{} {:?}", Rounds::name(), block)
}
