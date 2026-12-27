// The macro of `struct_in_a_macros_method` where nothing runs the cipher but another backend is run:
// neither the struct inside the method nor what its method calls is written, or both are.
use modes::{Backend, BlockClosure, Decrypt, Named, One};
use rounds::Rounds;

struct Plain(u8);

impl Backend for Plain {
    fn proc_block(&mut self, block: &mut [u8; 8]) { block[0] ^= self.0; }
}

impl Decrypt for Plain {
    fn decrypt_with_backend(&self, f: impl BlockClosure) -> [u8; 8] { f.call(&mut Plain(self.0)) }
}

pub fn run() -> String {
    let (mut one, block) = (Plain(32), One(*b"eightby."));
    let _cipher = Rounds::new(0x0123_4567_89ab_cdef);
    format!("{} {:?} {:?}", Rounds::name(), block.call(&mut one), Plain(1).decrypt_with_backend(One([0; 8])))
}
