//! A `GenericArray` that a struct reaches by raw pointers, as the blocks of a cipher are.

use generic_array::GenericArray;
use generic_array::typenum::{U2, U8};

struct Block {
    from: *const GenericArray<u8, U8>,
    to: *mut GenericArray<u8, U8>,
}

impl Block {
    fn get_out(&mut self) -> &mut GenericArray<u8, U8> {
        unsafe { &mut *self.to }
    }
    fn clone_in(&self) -> GenericArray<u8, U8> {
        unsafe { (&*self.from).clone() }
    }
}

fn turned(block: &mut Block) {
    let n = u64::from_be_bytes(block.clone_in().into());
    block.get_out().copy_from_slice(&n.rotate_left(8).to_be_bytes());
}

fn main() {
    let from = vec![1u8, 2, 3, 4, 5, 6, 7, 8, 9];
    let mut to = vec![0u8; 10];
    let mut block = Block {
        from: from.as_ptr() as *const GenericArray<u8, U8>,
        to: unsafe { to.as_mut_ptr().add(1) } as *mut GenericArray<u8, U8>,
    };
    turned(&mut block);
    println!("{:?} {:?}", from, to);
    let words = vec![7u32, 70000, 9];
    let two = unsafe { *(words.as_ptr().add(1) as *const GenericArray<u32, U2>) };
    println!("{:?}", two.as_slice());
}
