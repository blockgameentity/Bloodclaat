//! `Cow::Borrowed` handed to `map` over what a getter lends, as toml_edit's `encode_key`: the `Cow`
//! is a value of its own, which outlives the borrow it was made from.

use std::borrow::Cow;

#[derive(Clone, Debug)]
struct Repr {
    raw: String,
}

struct Key {
    repr: Option<Repr>,
    name: String,
}

impl Key {
    fn as_repr(&self) -> Option<&Repr> {
        self.repr.as_ref()
    }

    fn default_repr(&self) -> Repr {
        Repr { raw: format!("\"{}\"", self.name) }
    }
}

fn shown(key: &Key) -> String {
    let repr = key
        .as_repr()
        .map(Cow::Borrowed)
        .unwrap_or_else(|| Cow::Owned(key.default_repr()));
    repr.raw.clone()
}

fn main() {
    let set = Key { repr: Some(Repr { raw: "a.b".to_string() }), name: "a".to_string() };
    let plain = Key { repr: None, name: "c".to_string() };
    println!("{} {}", shown(&set), shown(&plain));
    println!("{}", set.repr.map(|r| r.raw).unwrap_or_default());
}
