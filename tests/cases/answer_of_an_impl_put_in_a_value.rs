//! What `K::lent(&value)` answers is put into a value that is answered in turn, where the trait's row says that the answer
//! may hold a slice of what is lent and the type named at the call says whether it does: protobuf's `some_from_f32`.
use std::sync::atomic::{AtomicU32, Ordering};

#[derive(Debug, Clone, PartialEq)]
enum ValueRef<'a> {
    Num(i64),
    Text(&'a str),
    Bytes(&'a [u8]),
}

trait Kind {
    type Value;
    fn lent(value: &Self::Value) -> ValueRef<'_>;
}

struct Whole;
struct Text;
struct Bytes;

impl Kind for Whole {
    type Value = i64;
    /// A number, which lends nothing.
    fn lent(value: &i64) -> ValueRef<'_> {
        ValueRef::Num(*value)
    }
}

impl Kind for Text {
    type Value = String;
    fn lent(value: &String) -> ValueRef<'_> {
        ValueRef::Text(value)
    }
}

impl Kind for Bytes {
    type Value = Vec<u8>;
    fn lent(value: &Vec<u8>) -> ValueRef<'_> {
        ValueRef::Bytes(value)
    }
}

#[derive(Debug)]
enum Held<'a> {
    Nothing,
    Some(ValueRef<'a>),
}

#[derive(Debug)]
struct Optional<'a>(Held<'a>);

impl<'a> Optional<'a> {
    fn some(value: ValueRef<'a>) -> Optional<'a> {
        Optional(Held::Some(value))
    }
    fn of_whole(value: &'a i64) -> Optional<'a> {
        Optional::some(Whole::lent(value))
    }
    fn of_text(value: &'a String) -> Optional<'a> {
        Optional::some(Text::lent(value))
    }
    fn of_bytes(value: &'a Vec<u8>) -> Optional<'a> {
        Optional::some(Bytes::lent(value))
    }
}

fn pair<'a>(k: &'a i64, v: &'a String) -> (ValueRef<'a>, ValueRef<'a>) {
    (Whole::lent(k), Text::lent(v))
}

fn generic<K: Kind>(value: &K::Value) -> bool {
    K::lent(value) == ValueRef::Num(7)
}

static READ: AtomicU32 = AtomicU32::new(0);

/// Reads itself off the front, as a certificate's parts do: one of its methods counts, so all leave their `impl`.
trait FromFront<'a, E>: Sized {
    fn front(rt: &'a [u8]) -> Result<(&'a [u8], Self), E>;
}

#[derive(Debug)]
struct Head {
    n: u8,
}

#[derive(Debug)]
struct Run<'a> {
    of: &'a [u8],
}

impl<'a> FromFront<'a, u32> for Head {
    fn front(rt: &'a [u8]) -> Result<(&'a [u8], Self), u32> {
        READ.fetch_add(1, Ordering::Relaxed);
        let (n, rest) = rt.split_first().ok_or(1u32)?;
        Ok((rest, Head { n: *n }))
    }
}

impl<'a> FromFront<'a, u32> for Run<'a> {
    fn front(rt: &'a [u8]) -> Result<(&'a [u8], Self), u32> {
        let (rest, head) = Head::front(rt)?;
        let n = head.n as usize;
        if rest.len() < n { Err(2) } else { Ok((&rest[n..], Run { of: &rest[..n] })) }
    }
}

/// A parameter that is called what a module is.
trait Plain {
    type Of;
    fn seen(rt: &Self::Of, std: &str) -> ValueRef<'static>;
    fn kept<'a>(rt: &'a Self::Of, std: &'a [u8]) -> ValueRef<'a>;
}

impl Plain for Whole {
    type Of = i64;
    fn seen(rt: &i64, std: &str) -> ValueRef<'static> {
        ValueRef::Num(*rt + std.len() as i64)
    }
    fn kept<'a>(rt: &'a i64, std: &'a [u8]) -> ValueRef<'a> {
        if *rt > 0 { ValueRef::Bytes(std) } else { ValueRef::Num(*rt) }
    }
}

fn fronts() {
    let bytes = [2u8, 5, 6, 1, 9, 4];
    let mut rest = &bytes[..];
    while let Ok((after, run)) = Run::front(rest) {
        println!("{run:?} {}", run.of.len());
        rest = after;
    }
    println!("{rest:?} {} {:?}", READ.load(Ordering::Relaxed), Head::front(&[]).map(|(_, h)| h));
    println!("{:?} {:?} {:?}", Whole::seen(&3, "four"), Whole::kept(&1, b"ab"), Whole::kept(&-1, b"ab"));
}

fn main() {
    fronts();
    println!("{:?} {:?}", Optional::of_whole(&7), Optional(Held::Nothing));
    let text = "seven".to_string();
    println!("{:?}", Optional::of_text(&text));
    let mut bytes = vec![7u8];
    println!("{:?}", Optional::of_bytes(&bytes));
    bytes.push(8);
    println!("{:?}", Optional::of_bytes(&bytes));
    println!("{:?}", pair(&3, &text));
    println!("{} {} {}", generic::<Whole>(&7), generic::<Text>(&text), generic::<Bytes>(&bytes));
}
