//! An error that shows static bytes kept in memory, made a `dyn Error`: rustls-webpki's, with its algorithm ids.
use std::error::Error;
use std::fmt;
use std::ops::Deref;
#[derive(Clone, Copy, PartialEq, Eq)]
struct AlgorithmId(&'static [u8]);
impl AlgorithmId { const fn from_slice(b: &'static [u8]) -> Self { Self(b) } }
impl fmt::Debug for AlgorithmId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { hex(f, self.0) }
}
impl Deref for AlgorithmId { type Target = [u8]; fn deref(&self) -> &[u8] { self.0 } }
fn hex<'a>(f: &mut fmt::Formatter<'_>, bytes: impl IntoIterator<Item = &'a u8>) -> fmt::Result {
    for (i, b) in bytes.into_iter().enumerate() { if i == 0 { write!(f, "0x")?; } write!(f, "{b:02x}")?; }
    Ok(())
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Context { id: Vec<u8>, supported: Vec<AlgorithmId> }
#[derive(Clone, Debug, PartialEq, Eq)]
enum CertError { BadDer, Expired { time: u64 }, Unsupported(Context) }
impl fmt::Display for CertError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{:?}", self) }
}
impl Error for CertError {}
static ECDSA: AlgorithmId = AlgorithmId::from_slice(&[6, 7, 42]);
fn check(n: u64) -> Result<u64, CertError> {
    match n {
        0 => Err(CertError::BadDer),
        1 => Err(CertError::Expired { time: 7 }),
        2 => Err(CertError::Unsupported(Context { id: vec![1, 2], supported: vec![ECDSA, AlgorithmId::from_slice(&[9])] })),
        _ => Ok(n),
    }
}
fn run(n: u64) -> Result<u64, Box<dyn Error + Send + Sync>> { let v = check(n)?; Ok(v + 1) }
fn main() {
    for n in 0..4 {
        match run(n) {
            Ok(v) => println!("ok {v}"),
            Err(e) => {
                println!("{e} / {e:?} / {}", e.source().is_none());
            }
        }
    }
    println!("{:#?}", run(2).unwrap_err());
}
