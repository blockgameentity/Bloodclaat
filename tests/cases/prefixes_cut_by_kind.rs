//! What a search over kinds answers holds the kind and what is left after its name was cut off.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Blob,
    Tree,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Blob => "blob",
            Kind::Tree => "tree",
        }
    }
}

fn parse(bytes: &[u8]) -> Result<(Kind, &[u8]), String> {
    let (kind, rest) = [Kind::Blob, Kind::Tree]
        .into_iter()
        .find_map(|kind| {
            let rest = bytes.strip_prefix(kind.name().as_bytes())?;
            rest.strip_prefix(b" ").map(|rest| (kind, rest))
        })
        .ok_or("no kind")?;
    let end = rest.iter().position(|&b| b == b':').ok_or("no end")?;
    let body = &rest[end + 1..];
    Ok((kind, body))
}

fn before<'a>(line: &'a [u8], kind: Kind) -> Option<(&'a [u8], usize)> {
    let rest = line.strip_suffix(kind.name().to_uppercase().as_bytes()).or_else(|| line.strip_suffix(kind.name().as_bytes()))?;
    Some((rest, line.len() - rest.len()))
}

fn main() {
    let text = b"tree 12:abc".to_vec();
    println!("{:?}", parse(&text));
    println!("{:?} {:?} {:?}", parse(b"blob :"), parse(b"blob"), parse(b"tree x"));
    println!("{:?} {:?} {:?}", before(b"a tree", Kind::Tree), before(b"a BLOB", Kind::Blob), before(b"tre", Kind::Tree));
}
