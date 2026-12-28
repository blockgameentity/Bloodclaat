//! A method that reads a value off the front of what it is lent, written as a function beside its `impl`, and that uses
//! what has no translation: it stops, and is not left with a name that is not there, as x509-parser's `from_der` was.
//@ gap: a static that leads back to itself through an enum
//@ gap: use of lent_front_that_uses_what_is_gone.NODE, which is not translated
enum Members {
    None,
    Struct { members: &'static [&'static Schema] },
    List { member: &'static Schema },
}

struct Schema {
    name: &'static str,
    members: Members,
}

static NODE: Schema = Schema { name: "node", members: Members::Struct { members: &[&LABEL, &CHILDREN] } };
static LABEL: Schema = Schema { name: "label", members: Members::None };
static CHILDREN: Schema = Schema { name: "children", members: Members::List { member: &NODE } };

trait FromFront<'a, E>: Sized {
    fn front(bytes: &'a [u8]) -> Result<(&'a [u8], Self), E>;
}

struct Head {
    n: u8,
}

struct Run<'a> {
    of: &'a [u8],
}

impl<'a> FromFront<'a, u32> for Head {
    fn front(bytes: &'a [u8]) -> Result<(&'a [u8], Self), u32> {
        let (n, rest) = bytes.split_first().ok_or(1u32)?;
        Ok((rest, Head { n: *n }))
    }
}

impl<'a> FromFront<'a, u32> for Run<'a> {
    fn front(bytes: &'a [u8]) -> Result<(&'a [u8], Self), u32> {
        let (rest, head) = Head::front(bytes)?;
        let n = head.n as usize + NODE.name.len();
        if rest.len() < n { Err(2) } else { Ok((&rest[n..], Run { of: &rest[..n] })) }
    }
}

pub fn run() -> String {
    let bytes = [0u8, 5, 6, 1, 9, 4];
    let known = match NODE.members {
        Members::None => 0,
        Members::Struct { members } => members.len(),
        Members::List { member } => member.name.len(),
    };
    match Run::front(&bytes) {
        Ok((rest, run)) => format!("{known} {} {}", rest.len(), run.of.len()),
        Err(e) => format!("{known} {e}"),
    }
}
