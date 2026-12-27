// A trait that a blanket gives to what has two others, asked of a struct over a parameter and of a parameter itself:
// spki's AlgorithmIdentifier<Params> and der's ContextSpecific<T>. The blanket is written per type.
pub trait EncodeValue {
    fn encode_value(&self) -> Vec<u8>;
}

pub trait Tagged {
    fn tag(&self) -> u8;
}

pub trait Encode {
    fn encode(&self) -> Vec<u8>;
    fn put<F: Fn(u8) -> u8>(&self, to: &mut Vec<u8>, change: F) {
        for x in self.encode() {
            to.push(change(x));
        }
    }
}

impl<T: EncodeValue + Tagged> Encode for T {
    fn encode(&self) -> Vec<u8> {
        let mut out = vec![self.tag()];
        out.extend(self.encode_value());
        out
    }
}

impl EncodeValue for u8 {
    fn encode_value(&self) -> Vec<u8> {
        vec![*self]
    }
}

impl Tagged for u8 {
    fn tag(&self) -> u8 {
        2
    }
}

pub struct Wrapped<P> {
    pub inner: P,
}

impl<P: EncodeValue> EncodeValue for Wrapped<P> {
    fn encode_value(&self) -> Vec<u8> {
        self.inner.encode_value()
    }
}

impl<P> Tagged for Wrapped<P> {
    fn tag(&self) -> u8 {
        48
    }
}

pub fn twice<P: EncodeValue>(of: &Wrapped<P>) -> Vec<u8> {
    let mut out = of.encode();
    of.put(&mut out, |x| x + 1);
    out
}

pub fn within<T: EncodeValue + Tagged>(of: &T) -> Vec<u8> {
    let mut out = of.encode();
    of.put(&mut out, |x| x + 1);
    out
}

pub fn run() -> String {
    format!("{:?} {:?} {:?}", twice(&Wrapped { inner: 7u8 }), within(&9u8), Encode::encode(&5u8))
}
