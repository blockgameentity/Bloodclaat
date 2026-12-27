//@ gap: impl Encode for Wrapped
// A trait that a blanket gives to what has two others, asked of a struct over a parameter
// within a block whose trait has a method with parameters of its own, so that it has no copy per type: spki's
// SubjectPublicKeyInfo<Params, Key> of an AlgorithmIdentifier<Params>.
pub trait EncodeValue {
    fn encode_value(&self) -> Vec<u8>;
    fn sized<F: Fn(usize) -> usize>(&self, by: F) -> usize {
        by(self.encode_value().len())
    }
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

pub struct Outer<P> {
    pub first: Wrapped<P>,
    pub rest: u8,
}

impl<P: EncodeValue> EncodeValue for Outer<P> {
    fn encode_value(&self) -> Vec<u8> {
        let mut out = self.first.encode();
        out.push(self.rest);
        out
    }
}

pub fn run() -> String {
    let of = Outer { first: Wrapped { inner: 7u8 }, rest: 1 };
    format!("{:?} {} {:?}", of.encode_value(), of.sized(|n| n + 1), Encode::encode(&5u8))
}
