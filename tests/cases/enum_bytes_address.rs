//@ gap: address of bytes an enum holds a copy of
#[derive(Clone)]
enum Content<'a> {
    Bytes(&'a [u8]),
    Seq(Vec<Content<'a>>),
}

fn starts_at(c: &Content, buffer: &[u8]) -> bool {
    match c {
        Content::Bytes(b) => b.as_ptr() == buffer.as_ptr(),
        Content::Seq(items) => items.iter().all(|i| starts_at(i, buffer)),
    }
}

fn main() {
    let buffer = vec![1u8, 2, 3];
    let tree = Content::Seq(vec![Content::Bytes(&buffer[..])]);
    println!("{}", starts_at(&tree.clone(), &buffer));
}
