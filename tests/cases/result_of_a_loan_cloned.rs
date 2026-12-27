// The value a method of the program lends in a `Result`, copied out by another: der-parser's as_oid_val.
#[derive(Clone, Debug, PartialEq)]
pub struct Oid {
    parts: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Fault {
    Kind(String),
}

pub enum Content {
    Oid(Oid),
    Text(String),
}

impl Content {
    pub fn as_oid(&self) -> Result<&Oid, Fault> {
        match self {
            Content::Oid(o) => Ok(o),
            Content::Text(t) => Err(Fault::Kind(t.clone())),
        }
    }

    // What it answers is passed on: BerObject::as_oid.
    pub fn passed(&self) -> Result<&Oid, Fault> {
        self.as_oid()
    }

    pub fn as_oid_val(&self) -> Result<Oid, Fault> {
        self.as_oid().cloned()
    }
}

pub fn run() -> String {
    let held = Content::Oid(Oid { parts: vec![1, 2] });
    let mut own = held.as_oid_val().unwrap();
    own.parts.push(3);
    format!("{:?} {:?} {:?} {:?}", held.passed(), own, held.as_oid(), Content::Text("t".to_string()).as_oid_val())
}
