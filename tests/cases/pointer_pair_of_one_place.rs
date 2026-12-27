//! Two raw pointers made from one `&mut`, one to read and one to write by, as `InOut` of the inout crate is: what is
//! written by the one is read by the other, and the owner has it afterwards.
use std::marker::PhantomData;

struct InOut<'inp, 'out, T> {
    in_ptr: *const T,
    out_ptr: *mut T,
    _pd: PhantomData<(&'inp T, &'out mut T)>,
}

impl<'inp, 'out, T> InOut<'inp, 'out, T> {
    fn reborrow<'a>(&'a mut self) -> InOut<'a, 'a, T> {
        Self { in_ptr: self.in_ptr, out_ptr: self.out_ptr, _pd: PhantomData }
    }
    fn get_in<'a>(&'a self) -> &'a T {
        unsafe { &*self.in_ptr }
    }
    fn get_out<'a>(&'a mut self) -> &'a mut T {
        unsafe { &mut *self.out_ptr }
    }
}

impl<'inp, 'out, T: Clone> InOut<'inp, 'out, T> {
    fn clone_in(&self) -> T {
        unsafe { (&*self.in_ptr).clone() }
    }
}

impl<'a, T> From<&'a mut T> for InOut<'a, 'a, T> {
    fn from(val: &'a mut T) -> Self {
        let p = val as *mut T;
        Self { in_ptr: p, out_ptr: p, _pd: PhantomData }
    }
}

trait Backend {
    fn proc_block(&mut self, block: InOut<'_, '_, Vec<u8>>);
}

struct Add(u8);

impl Backend for Add {
    fn proc_block(&mut self, mut block: InOut<'_, '_, Vec<u8>>) {
        let mut all = block.clone_in();
        for b in all.iter_mut() {
            *b += self.0;
        }
        *block.get_out() = all;
        println!("read back {:?}", block.get_in());
        self.0 += 1;
    }
}

struct Twice(Add);

impl Backend for Twice {
    fn proc_block(&mut self, mut block: InOut<'_, '_, Vec<u8>>) {
        self.0.proc_block(block.reborrow());
        self.0.proc_block(block);
    }
}

struct Ctx<'a> {
    block: InOut<'a, 'a, Vec<u8>>,
}

fn run<B: Backend>(ctx: Ctx<'_>, back: &mut B) {
    back.proc_block(ctx.block)
}

fn encrypt(back: &mut Twice, block: &mut Vec<u8>) {
    let block = block.into();
    run(Ctx { block }, back);
}

fn main() {
    let mut v = vec![1u8, 2, 3];
    let mut back = Twice(Add(4));
    encrypt(&mut back, &mut v);
    println!("{:?}", v);
    encrypt(&mut back, &mut v);
    println!("{:?}", v);
}
