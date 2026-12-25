// The waiting values of an argument, made room for and answered, as clap's
// ArgMatcher::pending_values_mut: the id is a shared text, and the source of the values is asserted.
use std::ffi::OsString;

#[derive(Clone, PartialEq, Eq, Debug)]
struct Id(std::borrow::Cow<'static, str>);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Identifier {
    Short,
    Index,
}

struct Pending {
    id: Id,
    ident: Option<Identifier>,
    raw_vals: Vec<OsString>,
    trailing_idx: Option<usize>,
}

struct Matcher {
    pending: Option<Pending>,
}

const MESSAGE: &str = "internal";

impl Matcher {
    fn pending_values_mut(&mut self, id: &Id, ident: Option<Identifier>, trailing_values: bool) -> &mut Vec<OsString> {
        let pending = self.pending.get_or_insert_with(|| Pending {
            id: id.clone(),
            ident,
            raw_vals: Default::default(),
            trailing_idx: None,
        });
        debug_assert_eq!(pending.id, *id, "{MESSAGE}");
        if ident.is_some() {
            debug_assert_eq!(pending.ident, ident, "{MESSAGE}");
        }
        if trailing_values {
            pending.trailing_idx.get_or_insert(pending.raw_vals.len());
        }
        &mut pending.raw_vals
    }
}

struct Arg {
    id: Id,
}

impl Arg {
    fn get_id(&self) -> &Id {
        &self.id
    }
}

fn record(matcher: &mut Matcher, arg: &Arg, text: &str, last: bool) -> usize {
    let values = matcher.pending_values_mut(arg.get_id(), Some(Identifier::Index), last);
    values.push(OsString::from(text));
    values.len()
}

pub fn run() -> String {
    let arg = Arg { id: Id("files".into()) };
    let mut matcher = Matcher { pending: None };
    let one = record(&mut matcher, &arg, "a", false);
    matcher.pending_values_mut(arg.get_id(), Some(Identifier::Index), false);
    let two = record(&mut matcher, &arg, "b", true);
    let p = matcher.pending.unwrap();
    format!("{one} {two} {:?} {:?} {:?} {:?}", p.id, p.ident, p.raw_vals, p.trailing_idx.map(|n| n + Identifier::Short as usize))
}
