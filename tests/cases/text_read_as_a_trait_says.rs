//! A trait that reads itself out of bytes, `fn from_bytes_unchecked(bytes: &[u8]) -> &Self`, for `str` and others, as zerovec's
//! `VarULE`: what is answered for text is text. One of the impls prints, so the methods are functions of their own.
trait Read {
    /// # Safety
    /// The bytes are text where text is asked for.
    unsafe fn from_bytes_unchecked(bytes: &[u8]) -> &Self;
}

impl Read for str {
    unsafe fn from_bytes_unchecked(bytes: &[u8]) -> &str {
        std::str::from_utf8_unchecked(bytes)
    }
}

impl Read for [u8] {
    unsafe fn from_bytes_unchecked(bytes: &[u8]) -> &[u8] {
        println!("read {}", bytes.len());
        &bytes[1..]
    }
}

fn length_of(bytes: &[u8]) -> usize {
    let text = unsafe { <str as Read>::from_bytes_unchecked(bytes) };
    text.chars().count()
}

fn main() {
    let bytes = "naïve".as_bytes().to_vec();
    let text: &str = unsafe { Read::from_bytes_unchecked(&bytes[..4]) };
    let raw: &[u8] = unsafe { Read::from_bytes_unchecked(&bytes[..3]) };
    println!("{text} {raw:?} {}", length_of(&bytes));
}
