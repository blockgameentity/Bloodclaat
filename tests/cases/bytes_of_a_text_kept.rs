//! The bytes of a text in a `Cow`, and a counted list made of one that is a `Vec` already.
use std::borrow::Cow;
use std::sync::Arc;

struct State(Arc<[u8]>);

struct Builder {
    repr: Vec<u8>,
}

impl Builder {
    fn to_state(&self) -> State {
        State(Arc::from(&*self.repr))
    }
}

fn whole<'a>(v: &'a str) -> Result<Cow<'a, [u8]>, String> {
    Ok(Cow::Borrowed(v.as_bytes()))
}

fn again<'a>(input: Cow<'a, str>, plain: bool) -> Cow<'a, [u8]> {
    match input {
        Cow::Borrowed(s) if plain => Cow::Borrowed(s.as_bytes()),
        Cow::Borrowed(s) => Cow::Owned(s.to_uppercase().into_bytes()),
        Cow::Owned(s) => Cow::Owned(s.into_bytes()),
    }
}

pub fn run() -> String {
    let b = Builder { repr: vec![3, 4] };
    let s = b.to_state();
    let t = b.to_state();
    format!("{:?} {} {:?} {:?} {:?} {:?}", s.0, s.0 == t.0, whole("ab"), again("xy".into(), true), again("xy".into(), false), again(String::from("z").into(), true))
}
