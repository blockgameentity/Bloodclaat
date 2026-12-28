use ule::{Parts, Read};

fn main() {
    let parts = Parts::new(b"\x05na\xc3\xafv\x01a\x03xyz".to_vec());
    for i in 0..4 {
        println!("{:?} {:?}", parts.text(i), parts.list(i));
    }
    println!("{:?} {:?}", parts.order(0, 1), parts.order(1, 7));
    println!("{:?} {:?}", <str as Read>::check(b"abc").is_ok(), <[u8] as Read>::check(b"a\0").is_ok());
    let text: &str = unsafe { Read::from_bytes_unchecked(b"said") };
    println!("{text}");
}
