// `Option<&T>` made an `Option<T>` by `map(ToOwned::to_owned)`, as rustls' process_alpn_protocol.
#[derive(Clone, Debug, PartialEq)]
pub struct Name(Vec<u8>);
pub struct State { name: Option<Name>, other: Option<Vec<u8>> }

fn choose(s: &mut State, offered: &[Name], selected: Option<&Name>, check: bool) -> Result<(), String> {
    s.name = selected.map(ToOwned::to_owned);
    s.other = selected.map(|n| n.0.to_owned());
    if let Some(n) = &s.name {
        if check && !offered.contains(n) { return Err(format!("{n:?} was not offered")); }
    }
    Ok(())
}

pub fn run() -> String {
    let mut s = State { name: None, other: None };
    let offered = [Name(b"h2".to_vec()), Name(b"h3".to_vec())];
    let a = choose(&mut s, &offered, Some(&offered[1]), true);
    let mut out = format!("{a:?} {:?} {:?}", s.name, s.other);
    let odd = Name(vec![1]);
    let b = choose(&mut s, &offered, Some(&odd), true);
    out += &format!(" {b:?} {:?}", s.name);
    let c = choose(&mut s, &offered, None, true);
    out + &format!(" {c:?} {:?} {:?}", s.name, s.other)
}
