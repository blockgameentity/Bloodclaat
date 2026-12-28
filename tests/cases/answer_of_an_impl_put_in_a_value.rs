//! What `K::lent(&value)` answers is put into a value that is answered in turn, where the trait's row says that the answer
//! may hold a slice of what is lent and the type named at the call says whether it does: protobuf's `some_from_f32`.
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

fn main() {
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
