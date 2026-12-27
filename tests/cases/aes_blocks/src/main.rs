//! The blocks of FIPS-197 through the aes crate itself, there and back with each length of key: a cipher that is a union
//! of two backends, cloned, whose block goes to it as a pair of raw pointers. The program checks them as well.
//@ gaps-in: aes cipher crypto-common generic-array inout typenum cpufeatures
use aes::cipher::generic_array::GenericArray;
use aes::cipher::{BlockDecrypt, BlockEncrypt, KeyInit};
use aes::{Aes128, Aes192, Aes256};

fn show(what: &str, block: &[u8]) {
    let hex: Vec<String> = block.iter().map(|b| format!("{b:02x}")).collect();
    println!("{what} {}", hex.concat());
}

// FIPS-197, appendices B and C.
fn main() {
    let plain: [u8; 16] = std::array::from_fn(|i| (i * 0x11) as u8);
    let key: [u8; 32] = std::array::from_fn(|i| i as u8);

    let small = Aes128::new(GenericArray::from_slice(&key[..16]));
    let mut block = GenericArray::from(plain);
    small.encrypt_block(&mut block);
    show("128", &block);
    assert_eq!(block[..4], [0x69, 0xc4, 0xe0, 0xd8]);
    let again = small.clone();
    drop(small);
    again.decrypt_block(&mut block);
    show("128 back", &block);
    assert_eq!(block[..], plain);

    let middle = Aes192::new(GenericArray::from_slice(&key[..24]));
    middle.encrypt_block(&mut block);
    show("192", &block);
    assert_eq!(block[..4], [0xdd, 0xa9, 0x7c, 0xa4]);
    middle.decrypt_block(&mut block);
    show("192 back", &block);

    let wide = Aes256::new(GenericArray::from_slice(&key));
    wide.encrypt_block(&mut block);
    show("256", &block);
    assert_eq!(block[..4], [0x8e, 0xa2, 0xb7, 0xca]);
    wide.decrypt_block(&mut block);
    show("256 back", &block);

    let key = [0x2b, 0x7e, 0x15, 0x16, 0x28, 0xae, 0xd2, 0xa6, 0xab, 0xf7, 0x15, 0x88, 0x09, 0xcf, 0x4f, 0x3c];
    let text = [0x32, 0x43, 0xf6, 0xa8, 0x88, 0x5a, 0x30, 0x8d, 0x31, 0x31, 0x98, 0xa2, 0xe0, 0x37, 0x07, 0x34];
    let mut block = GenericArray::from(text);
    Aes128::new(&GenericArray::from(key)).encrypt_block(&mut block);
    show("B", &block);
}
