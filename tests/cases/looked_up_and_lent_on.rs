// A map keyed by bytes asked by a slice, and what is found lent on as another struct, as webpki's find_serial.
use std::collections::BTreeMap;

pub struct Owned {
    serial: Vec<u8>,
    reason: Option<u8>,
}

#[derive(Debug)]
pub struct Borrowed<'a> {
    pub serial: &'a [u8],
    pub reason: Option<u8>,
}

impl Owned {
    pub fn borrow(&self) -> Borrowed<'_> {
        Borrowed { serial: &self.serial, reason: self.reason }
    }
}

pub struct List {
    certs: BTreeMap<Vec<u8>, Owned>,
}

impl List {
    pub fn find(&self, serial: &[u8]) -> Result<Option<Borrowed<'_>>, u8> {
        Ok(self.certs.get(serial).map(|owned| owned.borrow()))
    }
}

pub fn run() -> String {
    let mut certs = BTreeMap::new();
    certs.insert(vec![1, 2], Owned { serial: vec![1, 2], reason: Some(4) });
    certs.insert(vec![3], Owned { serial: vec![3], reason: None });
    let list = List { certs };
    format!("{:?} {:?} {:?}", list.find(&[1, 2]), list.find(&[3]), list.find(&[]))
}
