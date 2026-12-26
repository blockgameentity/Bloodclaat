// serde's `map_impl!`: the method of each `impl` declares its own generic `MapVisitor`, so two types and
// two blocks are written with one name in one module. Which one a value is, its `impl` tells.
mod parts {
    use std::collections::{BTreeMap, HashMap};
    use std::hash::Hash;
    use std::marker::PhantomData;

    pub trait Entries {
        fn next_entry<K: Read, V: Read>(&mut self) -> Result<Option<(K, V)>, String>;
    }

    pub trait Visitor: Sized {
        type Value;
        fn expecting(&self) -> String;
        fn visit_map<A: Entries>(self, _access: A) -> Result<Self::Value, String> {
            Err(format!("no map, expected {}", self.expecting()))
        }
    }

    pub trait Source: Sized {
        fn read_map<V: Visitor>(self, visitor: V) -> Result<V::Value, String>;
        fn read_text(self) -> Result<String, String>;
    }

    pub trait Read: Sized {
        fn read<S: Source>(source: S) -> Result<Self, String>;
    }

    impl Read for String {
        fn read<S: Source>(source: S) -> Result<Self, String> {
            source.read_text()
        }
    }

    impl Read for u64 {
        fn read<S: Source>(source: S) -> Result<Self, String> {
            let text = source.read_text()?;
            text.parse().map_err(|e| format!("{text}: {e}"))
        }
    }

    macro_rules! map_impl {
        ($ty:ident <K: $bound1:ident $(+ $bound2:ident)*, V>, $access:ident, $make:expr, $what:expr) => {
            impl<K: Read + $bound1 $(+ $bound2)*, V: Read> Read for $ty<K, V> {
                fn read<S: Source>(source: S) -> Result<Self, String> {
                    struct MapVisitor<K, V> {
                        marker: PhantomData<$ty<K, V>>,
                    }

                    impl<K: Read + $bound1 $(+ $bound2)*, V: Read> Visitor for MapVisitor<K, V> {
                        type Value = $ty<K, V>;

                        fn expecting(&self) -> String {
                            $what.to_string()
                        }

                        fn visit_map<A: Entries>(self, mut $access: A) -> Result<Self::Value, String> {
                            let mut values = $make;
                            while let Some((key, value)) = $access.next_entry()? {
                                values.insert(key, value);
                            }
                            Ok(values)
                        }
                    }

                    let visitor = MapVisitor { marker: PhantomData };
                    source.read_map(visitor)
                }
            }
        };
    }

    map_impl! { BTreeMap<K: Ord, V>, map, BTreeMap::new(), "a sorted map" }
    map_impl! { HashMap<K: Eq + Hash, V>, map, HashMap::new(), "a map" }
}

use parts::{Entries, Read, Source, Visitor};
use std::collections::{BTreeMap, HashMap};

struct Text<'a>(&'a str);

struct Pairs<'a> {
    rest: &'a str,
    seen: usize,
}

impl<'a> Entries for Pairs<'a> {
    fn next_entry<K: Read, V: Read>(&mut self) -> Result<Option<(K, V)>, String> {
        if self.rest.is_empty() {
            return Ok(None);
        }
        let (one, rest) = self.rest.split_once(';').unwrap_or((self.rest, ""));
        self.rest = rest;
        self.seen += 1;
        let (k, v) = one.split_once('=').ok_or_else(|| format!("entry {} has no =", self.seen))?;
        Ok(Some((K::read(Text(k))?, V::read(Text(v))?)))
    }
}

impl<'a> Source for Text<'a> {
    fn read_map<V: Visitor>(self, visitor: V) -> Result<V::Value, String> {
        match self.0.strip_prefix('{').and_then(|t| t.strip_suffix('}')) {
            Some(rest) => visitor.visit_map(Pairs { rest, seen: 0 }),
            None => Err(format!("{:?} is not {}", self.0, visitor.expecting())),
        }
    }
    fn read_text(self) -> Result<String, String> {
        Ok(self.0.to_string())
    }
}

fn main() {
    let sorted = BTreeMap::<String, u64>::read(Text("{b=2;a=1;b=3}"));
    println!("{sorted:?}");
    println!("{:?}", BTreeMap::<String, u64>::read(Text("{b=x}")));
    println!("{:?}", BTreeMap::<u64, String>::read(Text("{4=four;3}")));
    println!("{:?}", BTreeMap::<u64, String>::read(Text("none")));
    let hashed = HashMap::<String, u64>::read(Text("{one=1}"));
    println!("{hashed:?}");
    println!("{:?}", HashMap::<String, u64>::read(Text("1")));
}
