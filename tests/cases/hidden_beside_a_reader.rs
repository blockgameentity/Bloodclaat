// A trait with impls for char and u32 beside generic types that have nothing to do with it, one of them with effects, as rustls' PayloadU16.
use std::fmt::Debug;
use std::marker::PhantomData;

pub trait Width: Copy { type Raw: Copy + Debug; fn raw(self) -> Self::Raw; }
impl Width for char { type Raw = [u8; 3]; fn raw(self) -> [u8; 3] { let b = (self as u32).to_le_bytes(); [b[0], b[1], b[2]] } }
impl Width for u32 { type Raw = [u8; 4]; fn raw(self) -> [u8; 4] { self.to_le_bytes() } }

// Two impls of a std trait that Blood has as one type's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size(pub u64);
impl PartialEq<Size> for str { fn eq(&self, o: &Size) -> bool { self.len() as u64 == o.0 } }
impl PartialEq<Size> for String { fn eq(&self, o: &Size) -> bool { self.len() as u64 + 1 == o.0 } }

pub struct Reader<'a> { of: &'a [u8], at: usize }
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> { let s = self.of.get(self.at..self.at + n)?; self.at += n; Some(s) }
}

pub trait Codec<'a>: Debug + Sized { fn encode(&self, out: &mut Vec<u8>); fn read(r: &mut Reader<'a>) -> Result<Self, String>; }
pub trait Cardinality: Clone + Debug + Eq + PartialEq { const MIN: usize; }
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NonEmpty;
impl Cardinality for NonEmpty { const MIN: usize = 1; }
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MaybeEmpty;
impl Cardinality for MaybeEmpty { const MIN: usize = 0; }

#[derive(Clone, Eq, PartialEq)]
pub struct Payload<C: Cardinality>(pub Vec<u8>, PhantomData<C>);
impl<C: Cardinality> Debug for Payload<C> { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "P{:?}", self.0) } }
impl<'a, C: Cardinality> Codec<'a> for Payload<C> {
    fn encode(&self, out: &mut Vec<u8>) { out.push(self.0.len() as u8); out.extend_from_slice(&self.0); }
    fn read(r: &mut Reader<'a>) -> Result<Self, String> {
        let n = r.take(1).ok_or("short")?[0] as usize;
        if n > 90 { eprintln!("long"); }
        if n < C::MIN { return Err("empty".into()); }
        Ok(Self(r.take(n).ok_or("cut")?.to_vec(), PhantomData))
    }
}

#[derive(Debug)]
pub struct Host { name: Payload<NonEmpty>, rest: Payload<MaybeEmpty> }
impl<'a> Codec<'a> for Host {
    fn encode(&self, out: &mut Vec<u8>) { self.name.encode(out); self.rest.encode(out); }
    fn read(r: &mut Reader<'a>) -> Result<Self, String> { Ok(Host { name: Payload::<NonEmpty>::read(r)?, rest: Payload::read(r)? }) }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Held<T>(pub Vec<T>);
pub trait Lent<O>: Sized { fn lent(o: &O) -> Self; }
impl<T: Width> Lent<Held<T>> for Held<T> { fn lent(o: &Held<T>) -> Self { Held(o.0.clone()) } }

pub fn run() -> String {
    let mut from = Reader { of: &[2, 7, 8, 0, 0], at: 0 };
    let a = Payload::<NonEmpty>::read(&mut from);
    let b = Payload::<MaybeEmpty>::read(&mut from);
    let c = Payload::<NonEmpty>::read(&mut from);
    let host = Host::read(&mut Reader { of: &[1, 5, 1, 6], at: 0 });
    let mut out = Vec::new();
    if let Ok(h) = &host { h.encode(&mut out); }
    if let Ok(p) = &a { p.encode(&mut out); }
    let (d, e) = (Held::lent(&Held([5u32].to_vec())), Held::lent(&Held(['y'].to_vec())));
    format!("{a:?} {b:?} {c:?} {out:?} {:?} {:?} {} {} {} {} {host:?}", 'x'.raw(), 7u32.raw(), d.0[0], e.0[0], *"ab" == Size(2), String::from("ab") == Size(3))
}
