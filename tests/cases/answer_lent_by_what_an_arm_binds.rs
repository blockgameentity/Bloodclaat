//! An arm that answers what a method lends of the struct it binds, where that is no reference but a value with a slice in
//! it: protobuf's `DynamicFieldValue::as_ref`. What is answered outlives the arm and shows what the holder has then.
#[derive(Debug, PartialEq)]
enum Value<'a> {
    Num(u64),
    Bytes(&'a [u8]),
    Old(Single),
}

#[derive(Debug)]
enum Shown<'a> {
    One(Value<'a>),
    Two(Value<'a>, u64),
    Nothing,
}

#[derive(Debug, PartialEq)]
struct Kept(Vec<u8>);

impl Kept {
    fn seen(&self) -> Value<'_> {
        Value::Bytes(&self.0)
    }
}

#[derive(Debug, PartialEq)]
struct Single {
    value: Option<Kept>,
    or: u64,
}

struct Named {
    name: String,
    single: Single,
}

enum Field {
    Single(Single),
    Named { named: Named, times: u64 },
    Gone,
}

struct Holder {
    field: Field,
}

fn one(v: Value<'_>) -> Value<'_> {
    v
}

impl Single {
    fn shown(&self) -> Value<'_> {
        match &self.value {
            Some(v) => one(v.seen()),
            None if self.or == 7 => Value::Old(Single { value: None, or: self.or + 1 }),
            None => Value::Num(self.or),
        }
    }
}

impl Field {
    fn as_ref(&self) -> Shown<'_> {
        match self {
            Field::Single(s) => Shown::One(s.shown()),
            Field::Named { named, times } => Shown::Two(named.single.shown(), *times + named.name.len() as u64),
            Field::Gone => Shown::Nothing,
        }
    }

    fn kept(&self) -> Value<'_> {
        match self {
            Field::Single(Single { value: Some(k), .. }) => k.seen(),
            _ => Value::Num(0),
        }
    }
}

impl Holder {
    fn look(&self) -> Shown<'_> {
        match &self.field {
            Field::Single(s) if s.or > 100 => Shown::Nothing,
            Field::Single(s) => {
                let v = s.shown();
                Shown::Two(v, s.or)
            }
            other => other.as_ref(),
        }
    }
}

fn main() {
    let fields = vec![
        Field::Single(Single { value: Some(Kept(vec![1, 2, 3])), or: 0 }),
        Field::Single(Single { value: None, or: 7 }),
        Field::Named { named: Named { name: "ab".to_string(), single: Single { value: Some(Kept(vec![9])), or: 1 } }, times: 4 },
        Field::Gone,
    ];
    let shown: Vec<Shown> = fields.iter().map(|f| f.as_ref()).collect();
    println!("{:?}", shown);
    for f in &fields {
        println!("{:?} {}", f.kept(), f.kept() == Value::Num(0));
    }
    let mut h = Holder { field: Field::Single(Single { value: Some(Kept(vec![5, 6])), or: 3 }) };
    println!("{:?}", h.look());
    h.field = Field::Gone;
    println!("{:?}", h.look());
}
