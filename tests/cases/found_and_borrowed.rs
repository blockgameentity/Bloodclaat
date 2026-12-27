// A map by lists asked by a slice, its value handed on as a borrowed form of itself, as webpki's find_serial.
use std::collections::BTreeMap;
#[derive(Debug, Clone)]
pub struct Owned { serial: Vec<u8>, date: u64, reason: Option<u8> }
#[derive(Debug)]
pub struct Borrowed<'a> { serial: &'a [u8], date: u64, reason: Option<u8> }
impl Owned { pub fn borrow(&self) -> Borrowed<'_> { Borrowed { serial: &self.serial, date: self.date, reason: self.reason } } }
#[derive(Debug, Clone)]
pub struct List { revoked: BTreeMap<Vec<u8>, Owned>, issuer: Vec<u8>, next: Option<Vec<u8>> }
impl List {
    fn find(&self, serial: &[u8]) -> Result<Option<Borrowed<'_>>, String> { Ok(self.revoked.get(serial).map(|o| o.borrow())) }
}
pub fn run() -> String {
    let all = [Owned { serial: vec![1, 2], date: 4, reason: None }, Owned { serial: vec![3], date: 5, reason: Some(1) }];
    let l = List { revoked: all.iter().map(|o| (o.serial.to_vec(), o.clone())).collect(), issuer: vec![9], next: None };
    let key = [0u8, 3, 1];
    format!("{:?} {:?} {:?} {:?}", l.find(&key[1..2]), l.find(&[1, 2]).unwrap().map(|b| b.serial.len() + b.date as usize), l.find(&key).is_ok(), l)
}
