fn found(text: &[u8], c: char) -> Option<usize> {
    let mut buf = [0; 4];
    let needle = c.encode_utf8(&mut buf);
    let needle = needle.as_bytes();
    text.windows(needle.len()).position(|w| w == needle)
}

fn main() {
    println!("{:?}", found("naïve".as_bytes(), 'ï'));
    println!("{:?}", found(b"abc", 'z'));
}
