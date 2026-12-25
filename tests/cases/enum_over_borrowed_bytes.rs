#[derive(Debug, Clone, PartialEq)]
enum Content<'a> {
    Number(u64),
    Text(&'a str),
    Bytes(&'a [u8]),
    Seq(Vec<Content<'a>>),
}

fn deep<'a>(c: &Content<'a>) -> Content<'a> {
    match *c {
        Content::Number(n) => Content::Number(n),
        Content::Text(s) => Content::Text(s),
        Content::Bytes(b) => Content::Bytes(b),
        Content::Seq(ref items) => Content::Seq(items.iter().map(deep).collect()),
    }
}

fn size(c: &Content) -> usize {
    match c {
        Content::Number(_) => 1,
        Content::Text(s) => s.len(),
        Content::Bytes(b) => b.len(),
        Content::Seq(items) => items.iter().map(size).sum(),
    }
}

fn main() {
    let buffer: Vec<u8> = (0..16).collect();
    let text = String::from("abcdef");
    {
        let tree = Content::Seq(vec![
            Content::Bytes(&buffer[..3]),
            Content::Seq(vec![Content::Bytes(&buffer[3..9]), Content::Number(7)]),
            Content::Text(&text),
        ]);
        let copy = deep(&tree);
        let other = copy.clone();
        println!("{} {}", copy == tree, size(&other));
        drop(tree);
        println!("{other:?}");
    }
    let first = buffer[0];
    drop(buffer);
    println!("{first}");
}
