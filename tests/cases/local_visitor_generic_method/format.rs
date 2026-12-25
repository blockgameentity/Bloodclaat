//! A format and its tree of values, as `serde_json`: the visitor is declared inside the method
//! that hands it over, names its method's parameter apart from the trait's, and comes back to itself
//! through the access to a map, which holds a `&mut`.
use base::{Deserialize, DeserializeSeed, Deserializer, Error, MapAccess, Visitor};
use std::fmt;

pub struct Bad(pub u32);
impl Error for Bad {
    fn custom(at: u32) -> Bad {
        Bad(at)
    }
}

pub struct Machine<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Machine<'_> {
    fn take(&mut self) -> u8 {
        let c = self.bytes.get(self.at).copied().unwrap_or(0);
        self.at += 1;
        c
    }
}

struct Entries<'a, 'b> {
    de: &'a mut Machine<'b>,
    open: bool,
}

impl<'de> MapAccess<'de> for Entries<'_, '_> {
    type Error = Bad;
    fn next_key_seed<K: DeserializeSeed<'de>>(&mut self, seed: K) -> Result<Option<K::Value>, Bad> {
        if !self.open || self.de.take() != b',' {
            self.open = false;
            return Ok(None);
        }
        seed.deserialize(&mut *self.de).map(Some)
    }
    fn next_value_seed<V: DeserializeSeed<'de>>(&mut self, seed: V) -> Result<V::Value, Bad> {
        seed.deserialize(&mut *self.de)
    }
}

impl<'de> Deserializer<'de> for &mut Machine<'_> {
    type Error = Bad;
    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Bad> {
        match self.take() {
            b'{' => visitor.visit_map(Entries { de: self, open: true }),
            c @ b'0'..=b'9' => visitor.visit_num(u32::from(c - b'0')),
            c => Err(Bad(u32::from(c))),
        }
    }
}

pub enum Tree {
    Leaf(u32),
    Node(Vec<(Tree, Tree)>),
}

struct First;

impl<'de> DeserializeSeed<'de> for First {
    type Value = Tree;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Tree, D::Error> {
        <Tree as Deserialize>::deserialize(d)
    }
}

impl<'de> Deserialize<'de> for Tree {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Tree, D::Error> {
        struct TreeVisitor;
        impl<'de> Visitor<'de> for TreeVisitor {
            type Value = Tree;
            fn visit_num<E: Error>(self, n: u32) -> Result<Tree, E> {
                Ok(Tree::Leaf(n))
            }
            fn visit_map<V: MapAccess<'de>>(self, mut access: V) -> Result<Tree, V::Error> {
                let mut all = Vec::new();
                match access.next_key_seed(First)? {
                    Some(first) => {
                        all.push((first, access.next_value()?));
                        while let Some(entry) = access.next_entry()? {
                            all.push(entry);
                        }
                    }
                    None => {}
                }
                Ok(Tree::Node(all))
            }
        }
        d.deserialize_any(TreeVisitor)
    }
}

impl fmt::Display for Tree {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Tree::Leaf(n) => write!(f, "{n}"),
            Tree::Node(all) => {
                f.write_str("(")?;
                for (key, value) in all {
                    write!(f, " {key}:{value}")?;
                }
                f.write_str(")")
            }
        }
    }
}

pub fn read(text: &str) -> Result<Tree, Bad> {
    let mut machine = Machine { bytes: text.as_bytes(), at: 0 };
    Tree::deserialize(&mut machine)
}
