// `None | Some(TRUE_VALUE)` where the constant is a struct, as icu_locale_core's `Value::from_subtag`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Letter {
    End = 0,
    A = 97,
    B = 98,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Tag([Letter; 2]);

const TRUE_VALUE: Tag = Tag([Letter::A, Letter::End]);

fn kept(tag: Option<Tag>) -> Vec<Tag> {
    match tag {
        None | Some(TRUE_VALUE) => Vec::new(),
        Some(other) => vec![other],
    }
}

fn main() {
    println!("{:?} {:?}", kept(None), kept(Some(Tag([Letter::A, Letter::End]))));
    println!("{:?}", kept(Some(Tag([Letter::A, Letter::B]))));
}
