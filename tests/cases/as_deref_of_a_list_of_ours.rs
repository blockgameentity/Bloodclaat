// `as_deref` of an `Option` of a type with its own `Deref` to a list, which walks to a field or asks a
// function, as rustls has it for its certificate chain and its protocol name.
use std::ops::Deref;

#[derive(Clone, Debug)]
struct Cert(Vec<u8>);

#[derive(Clone, Debug)]
struct Chain(Vec<Cert>);

impl Deref for Chain {
    type Target = [Cert];

    fn deref(&self) -> &[Cert] {
        &self.0
    }
}

#[derive(Clone, Debug)]
struct Payload(Vec<u8>);

#[derive(Clone, Debug)]
struct Name(Payload);

impl AsRef<[u8]> for Name {
    fn as_ref(&self) -> &[u8] {
        self.0.0.as_slice()
    }
}

impl Deref for Name {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        self.as_ref()
    }
}

struct Label {
    text: String,
}

impl Deref for Label {
    type Target = str;

    fn deref(&self) -> &str {
        &self.text
    }
}

struct State {
    chain: Option<Chain>,
    protocol: Option<Name>,
    label: Option<Label>,
}

impl State {
    fn chain(&self) -> Option<&[Cert]> {
        self.chain.as_deref()
    }

    fn label(&self) -> Option<&str> {
        self.label.as_deref()
    }

    fn same(&self, other: &Option<Name>) -> bool {
        self.label.is_some() && other.as_ref().map(|p| &p.0.0[..]) == self.protocol.as_deref()
    }
}

fn main() {
    let full = State {
        chain: Some(Chain(vec![Cert(vec![1, 2]), Cert(vec![3])])),
        protocol: Some(Name(Payload(b"h2".to_vec()))),
        label: Some(Label { text: "first".to_string() }),
    };
    let none = State { chain: None, protocol: None, label: None };
    for s in [&full, &none] {
        match s.chain() {
            Some(certs) => println!("{} certificates, the first {:?}", certs.len(), certs[0]),
            None => println!("no chain"),
        }
        println!("{:?} {:?}", s.protocol.as_deref(), s.label());
        println!("{}", s.chain.as_deref().map_or(0, |c| c.len()));
        println!("{} {}", s.same(&Some(Name(Payload(b"h2".to_vec())))), s.same(&None));
        if let Some(p) = s.protocol.as_deref() {
            println!("{}", p.len());
        }
    }
}
