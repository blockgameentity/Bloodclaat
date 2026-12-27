// A generic holder of what lends bytes, given a `&Vec<u8>` and asked for it as a slice, as aws-lc-rs' UnparsedPublicKey.
#[derive(Clone)]
pub struct Key<B: AsRef<[u8]>> { alg: &'static u8, bytes: B }

impl<B: AsRef<[u8]>> Key<B> {
    pub fn new(alg: &'static u8, bytes: B) -> Self { Key { alg, bytes } }
    pub fn algorithm(&self) -> &'static u8 { self.alg }
    pub fn bytes(&self) -> &B { &self.bytes }
}

static ALG: u8 = 4;

pub fn agree<F, R, E>(own: u8, peer: &[u8], bad: E, f: F) -> Result<R, E> where F: FnOnce(&[u8]) -> Result<R, E> {
    if peer.is_empty() { return Err(bad); }
    let s: Vec<u8> = peer.iter().map(|x| x ^ own).collect();
    f(&s)
}

pub struct Public(pub Vec<u8>);

fn encap(enc: &[u8], to: &Public) -> Result<Vec<u8>, String> {
    let pk = Key::new(&ALG, &to.0);
    let context = [enc.as_ref(), pk.bytes()].concat();
    let secret = agree(*pk.algorithm(), pk.bytes(), "bad".to_string(), |dh| Ok([dh, &context[..]].concat()))?;
    Ok(secret)
}

pub fn run() -> String {
    format!("{:?} {:?}", encap(&[1, 2], &Public(vec![5, 6, 7])), encap(&[1], &Public(vec![])))
}
