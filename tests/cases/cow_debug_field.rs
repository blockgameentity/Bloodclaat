use std::borrow::Cow;

#[derive(Debug)]
enum Request<'a> {
    Unknown(u8, Cow<'a, [u8]>),
    Named(Cow<'a, str>),
}

fn owned(r: &Request<'_>) -> bool {
    match r {
        Request::Unknown(_, bytes) => matches!(bytes, Cow::Owned(_)),
        Request::Named(name) => matches!(name, Cow::Owned(_)),
    }
}

fn main() {
    let bytes = [1u8, 2, 3];
    let all = vec![
        Request::Unknown(7, Cow::Borrowed(&bytes[..])),
        Request::Unknown(8, Cow::Owned(vec![4, 5])),
        Request::Named(Cow::Borrowed("seen")),
        Request::Named(Cow::Owned("kept".to_string())),
    ];
    for r in &all {
        println!("{r:?} {}", owned(r));
    }
}
