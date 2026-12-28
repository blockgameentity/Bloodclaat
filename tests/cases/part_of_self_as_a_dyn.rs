// A part of `self` lent as a `&dyn` of another trait: by a trait's method that every scheme writes so, also called through a
// shared one, and in a `Some`.
use std::fmt::Debug;
use std::sync::Arc;

trait Sign: Debug {
    fn sign(&self, text: &str) -> String;
}

trait Scheme {
    fn id(&self) -> &str;
    fn signer(&self) -> &dyn Sign;
}

#[derive(Debug, Default)]
struct Plain;

impl Sign for Plain {
    fn sign(&self, text: &str) -> String {
        text.to_string()
    }
}

#[derive(Debug)]
struct Keyed {
    key: String,
}

impl Sign for Keyed {
    fn sign(&self, text: &str) -> String {
        format!("{text}+{}", self.key)
    }
}

#[derive(Default)]
struct NoScheme {
    signer: Plain,
}

impl Scheme for NoScheme {
    fn id(&self) -> &str {
        "none"
    }
    fn signer(&self) -> &dyn Sign {
        &self.signer
    }
}

struct KeyScheme {
    signer: Keyed,
}

impl Scheme for KeyScheme {
    fn id(&self) -> &str {
        "key"
    }
    fn signer(&self) -> &dyn Sign {
        &self.signer
    }
}

#[derive(Clone)]
struct Shared(Arc<dyn Scheme>);

impl Scheme for Shared {
    fn id(&self) -> &str {
        self.0.id()
    }
    fn signer(&self) -> &dyn Sign {
        self.0.signer()
    }
}

struct Maybe(Keyed, bool);

impl Maybe {
    fn if_enabled(&self) -> Option<&dyn Sign> {
        if self.1 {
            Some(&self.0)
        } else {
            None
        }
    }
}

fn main() {
    let all = [
        Shared(Arc::new(NoScheme::default())),
        Shared(Arc::new(KeyScheme { signer: Keyed { key: "k".to_string() } })),
    ];
    for s in &all {
        let signer = s.signer();
        println!("{} {} {:?}", s.id(), signer.sign("a"), signer);
    }
    for on in [true, false] {
        let m = Maybe(Keyed { key: "m".to_string() }, on);
        println!("{:?}", m.if_enabled().map(|s| s.sign("b")));
        if let Some(s) = m.if_enabled() {
            println!("{}", s.sign("c"));
        }
    }
}
