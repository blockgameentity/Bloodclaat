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

// An arm that takes the rest by a name closes the match too, as base64ct's `Line::trim_end` and const-oid's parser.
fn trimmed(line: &[u8]) -> &[u8] {
    match line {
        [rest @ .., b'\r', b'\n'] => rest,
        [rest @ .., b'\n'] => rest,
        line => line,
    }
}

fn digit(byte: u8) -> Result<u8, u8> {
    match byte {
        b'0'..=b'9' | b'-' => Ok(byte),
        other => Err(other),
    }
}

// And one that names each part of a tuple, as num-bigint's `mul`.
fn times(a: &[u8], b: &[u8]) -> Vec<u8> {
    match (a, b) {
        (&[], _) | (_, &[]) => Vec::new(),
        (_, &[digit]) => a.iter().map(|x| x * digit).collect(),
        (&[digit], _) => b.iter().map(|x| x * digit).collect(),
        (x, y) => x.iter().zip(y).map(|(x, y)| x * y).collect(),
    }
}

fn main() {
    println!("{:?} {:?} {:?} {:?}", times(&[], &[1]), times(&[2, 3], &[4]), times(&[5], &[1, 2]), times(&[1, 2], &[3, 4]));
    println!("{:?} {:?} {:?}", trimmed(b"ab\r\n"), trimmed(b"ab\n"), trimmed(b"ab"));
    println!("{:?} {:?}", digit(b'7'), digit(b'x'));
    println!("{:?} {:?}", kept(None), kept(Some(Tag([Letter::A, Letter::End]))));
    println!("{:?}", kept(Some(Tag([Letter::A, Letter::B]))));
}
