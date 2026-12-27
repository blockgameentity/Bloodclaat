//! A `GenericArray` given up for a plain array where a parameter asks for one: des reads its blocks so.
use generic_array::GenericArray;
use generic_array::typenum::{U2, U8};

struct Block<T>(T);

impl<T: Clone> Block<T> {
    fn clone_in(&self) -> T {
        self.0.clone()
    }
}

fn sum(parts: [u8; 8]) -> u32 {
    parts.iter().map(|&p| p as u32).sum()
}

fn lent(list: &GenericArray<u8, U8>) -> &[u8; 8] {
    list.as_ref()
}

fn joined(names: [String; 2]) -> String {
    names.join("-")
}

fn main() {
    let block: Block<GenericArray<u8, U8>> = Block(GenericArray::clone_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8]));
    let mut data = u64::from_be_bytes(block.clone_in().into());
    data = data.rotate_left(8);
    println!("{data:x} {}", sum(block.clone_in().into()));
    let mut out = block.clone_in();
    out.copy_from_slice(&data.to_be_bytes());
    println!("{:?} {}", out.as_slice(), u64::from_le_bytes(out.into()));
    // Lent as the array, as aes reads its key.
    println!("{}", sum(*lent(&block.0)));
    let names: GenericArray<String, U2> = [String::from("a"), String::from("b")].into();
    println!("{} {}", joined(names.clone().into()), names.len());
}
