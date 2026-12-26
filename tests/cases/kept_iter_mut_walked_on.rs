// A struct that keeps a `slice::IterMut` over a lent list, walked on with `by_ref` from call to call while entries are
// taken out: serde's FlatStructAccess, made by FlatMapDeserializer. What is left stays with the owner.
use std::marker::PhantomData;
use std::slice;

type Entry = Option<(String, u32)>;

trait MapAccess {
    type Error;
    fn next_key(&mut self) -> Result<Option<String>, Self::Error>;
    fn next_value(&mut self) -> Result<u32, Self::Error>;
}

trait Visitor {
    type Value;
    fn visit_map<A: MapAccess>(self, map: A) -> Result<Self::Value, A::Error>;
}

trait Failure {
    fn custom(text: &str) -> Self;
}

impl Failure for String {
    fn custom(text: &str) -> Self {
        text.to_owned()
    }
}

struct FlatMap<'a, E>(&'a mut Vec<Entry>, PhantomData<E>);

struct FlatStruct<'a, E> {
    iter: slice::IterMut<'a, Entry>,
    pending: Option<u32>,
    fields: &'static [&'static str],
    marker: PhantomData<E>,
}

fn take_entry(entry: &mut Entry, recognized: &[&str]) -> Entry {
    let known = match entry {
        None => false,
        Some((k, _v)) => recognized.contains(&k.as_str()),
    };
    if known { entry.take() } else { None }
}

impl<'a, E: Failure> MapAccess for FlatStruct<'a, E> {
    type Error = E;

    fn next_key(&mut self) -> Result<Option<String>, E> {
        for entry in self.iter.by_ref() {
            if let Some((key, value)) = take_entry(entry, self.fields) {
                if key == "bad" {
                    return Err(E::custom("a bad key"));
                }
                self.pending = Some(value);
                return Ok(Some(key));
            }
        }
        Ok(None)
    }

    fn next_value(&mut self) -> Result<u32, E> {
        match self.pending.take() {
            Some(value) => Ok(value),
            None => Err(E::custom("value is missing")),
        }
    }
}

impl<'a, E: Failure> FlatMap<'a, E> {
    fn deserialize_struct<V: Visitor>(self, fields: &'static [&'static str], visitor: V) -> Result<V::Value, E> {
        visitor.visit_map(FlatStruct { iter: self.0.iter_mut(), pending: None, fields, marker: PhantomData })
    }
}

struct Sum;

impl Visitor for Sum {
    type Value = (String, u32);

    fn visit_map<A: MapAccess>(self, mut map: A) -> Result<(String, u32), A::Error> {
        let mut names = String::new();
        let mut sum = 0;
        while let Some(key) = map.next_key()? {
            names += &key;
            sum += map.next_value()?;
        }
        Ok((names, sum))
    }
}

pub fn run() -> String {
    let entry = |name: &str, value: u32| Some((name.to_owned(), value));
    let mut out = String::new();
    let mut entries = vec![entry("cores", 8), entry("age", 1), None, entry("free", 3), entry("bad", 4), entry("late", 5)];
    for fields in [&["free", "cores"][..], &["none"], &["age", "bad", "late"], &["late"], &[]] {
        let seen: Result<(String, u32), String> = FlatMap(&mut entries, PhantomData).deserialize_struct(fields, Sum);
        out += &format!("{seen:?} {entries:?}\n");
    }
    let mut empty = Vec::new();
    let seen: Result<(String, u32), String> = FlatMap(&mut empty, PhantomData).deserialize_struct(&["x"], Sum);
    out + &format!("{seen:?} {empty:?}")
}
