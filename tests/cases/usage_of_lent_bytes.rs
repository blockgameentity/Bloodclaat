// A usage that holds lent bytes, given by value to a method over any validator, as webpki's KeyUsage.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Input<'a> { value: &'a [u8] }
impl<'a> Input<'a> { pub const fn new(value: &'a [u8]) -> Self { Input { value } } fn len(&self) -> usize { self.value.len() } }

#[derive(Clone, Copy)]
struct PurposeId<'a> { oid: Input<'a> }
impl std::fmt::Debug for PurposeId<'_> { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "PurposeId(")?; for b in self.oid.value { write!(f, "{b}.")?; } write!(f, ")") } }
impl PartialEq<Self> for PurposeId<'_> { fn eq(&self, other: &Self) -> bool { self.oid == other.oid } }
impl Eq for PurposeId<'_> {}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Asked { Required(PurposeId<'static>), IfPresent(PurposeId<'static>) }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct KeyUsage { inner: Asked }
static SERVER: &[u8] = &[43, 6, 1];
impl KeyUsage {
    pub const fn server() -> Self { Self::if_present(SERVER) }
    pub const fn if_present(oid: &'static [u8]) -> Self { Self { inner: Asked::IfPresent(PurposeId { oid: Input::new(oid) }) } }
    pub const fn required(oid: &'static [u8]) -> Self { Self { inner: Asked::Required(PurposeId { oid: Input::new(oid) }) } }
}

pub trait Validator { fn validate(&self, present: &[&[u8]]) -> Result<(), String>; }
impl Validator for KeyUsage {
    fn validate(&self, present: &[&[u8]]) -> Result<(), String> {
        let (id, must) = match self.inner { Asked::Required(id) => (id, true), Asked::IfPresent(id) => (id, false) };
        if present.is_empty() && !must { return Ok(()); }
        if present.iter().any(|p| Input::new(p) == id.oid) { Ok(()) } else { Err(format!("{id:?} of {} missing", id.oid.len())) }
    }
}

struct Options<'a, V> { usage: V, present: &'a [&'a [u8]], depth: u8 }
impl<V: Validator> Options<'_, V> { fn build(&self, from: u8) -> Result<u8, String> { self.usage.validate(self.present)?; Ok(from + self.depth) } }

pub struct Cert { depth: u8 }
impl Cert {
    pub fn verify(&self, usage: impl Validator, present: &[&[u8]]) -> Result<u8, String> { Options { usage, present, depth: self.depth }.build(1) }
}

pub fn run() -> String {
    let c = Cert { depth: 4 };
    let u = KeyUsage::server();
    format!("{:?} {:?} {:?} {u:?} {}", c.verify(u, &[]), c.verify(u, &[&[1, 2]]), c.verify(KeyUsage::required(&[9]), &[&[1], &[9]]), u == KeyUsage::required(SERVER))
}
