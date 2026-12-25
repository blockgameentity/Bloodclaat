//! A derived `Default` over a field that is a `Cow` whose variant is asked, as x11rb's requests: the
//! default is the owned one.

use std::borrow::Cow;

#[derive(Default)]
struct Request<'a> {
    id: u8,
    data: Cow<'a, [u8]>,
}

fn owned(request: &Request) -> bool {
    matches!(request.data, Cow::Owned(_))
}

fn main() {
    let made = Request::default();
    let lent = [1u8, 2];
    let given = Request { id: 3, data: Cow::Borrowed(&lent[..]) };
    println!("{} {} {}", made.id, made.data.len(), owned(&made));
    println!("{} {} {}", given.id, given.data.len(), owned(&given));
}
