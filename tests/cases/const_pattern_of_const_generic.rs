#[derive(PartialEq, Eq, Clone, Copy)]
struct Tiny<const N: usize> {
    bytes: [u8; N],
}

#[derive(PartialEq, Eq, Clone, Copy)]
struct Tag(Tiny<3>);

const YES: Tag = Tag(Tiny { bytes: *b"yes" });

fn says(t: Option<Tag>) -> &'static str {
    match t {
        Some(YES) => "yes",
        Some(_) => "other",
        None => "nothing",
    }
}

fn main() {
    println!("{}", says(Some(Tag(Tiny { bytes: *b"yes" }))));
    println!("{}", says(Some(Tag(Tiny { bytes: *b"nay" }))));
    println!("{}", says(None));
}
