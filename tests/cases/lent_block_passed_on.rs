//! A struct that is made of a `&mut` and passed on by value through two calls to a method of a trait, which writes to
//! what was lent: the block of a cipher on its way to what encrypts it.
struct Block<'a, T> {
    at: &'a mut T,
}
impl<'a, T> From<&'a mut T> for Block<'a, T> {
    fn from(at: &'a mut T) -> Self {
        Block { at }
    }
}
impl<'a, T: Clone> Block<'a, T> {
    fn clone_in(&self) -> T {
        self.at.clone()
    }
    fn get_out(&mut self) -> &mut T {
        self.at
    }
}
trait Backend {
    fn proc_block(&mut self, block: Block<'_, Vec<u8>>);
}
trait Closure {
    fn call<B: Backend>(self, backend: &mut B);
}
struct Ctx<'a> {
    block: Block<'a, Vec<u8>>,
}
impl<'a> Closure for Ctx<'a> {
    fn call<B: Backend>(self, backend: &mut B) {
        backend.proc_block(self.block)
    }
}
trait Encrypt {
    fn with_backend(&self, f: impl Closure);
    fn encrypt(&self, block: &mut Vec<u8>) {
        let block = block.into();
        self.with_backend(Ctx { block });
    }
}
struct Add(u8);
struct AddBack<'a>(&'a Add);
impl<'a> Backend for AddBack<'a> {
    fn proc_block(&mut self, mut block: Block<'_, Vec<u8>>) {
        let mut all = block.clone_in();
        for b in all.iter_mut() {
            *b += (self.0).0;
        }
        *block.get_out() = all;
    }
}
impl Encrypt for Add {
    fn with_backend(&self, f: impl Closure) {
        f.call(&mut AddBack(self))
    }
}
fn main() {
    let mut v = vec![1u8, 2, 3];
    Add(4).encrypt(&mut v);
    println!("{:?}", v);
    Add(1).encrypt(&mut v);
    println!("{:?}", v);
}
