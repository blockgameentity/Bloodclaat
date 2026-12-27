// A constant list of byte strings kept in a struct as a list of slices, as webpki's distrusted keys.
const LISTED: &[&[u8]] = &[b"0\x10abc", b"0\x11de", &[1, 2, 3]];
const NONE: &[&[u8]] = &[];
struct Options<'a> { distrusted: &'a [&'a [u8]], depth: usize }
impl Options<'_> { fn build(&self, key: &[u8]) -> Result<usize, String> { if self.distrusted.contains(&key) || self.distrusted.iter().any(|k| k.len() > 90) { return Err("distrusted".into()); } Ok(self.depth) } }
fn verify(key: &[u8]) -> Result<usize, String> { Options { distrusted: LISTED, depth: 2 }.build(key) }
fn longest(of: &[&[u8]]) -> usize { of.iter().map(|k| k.len()).max().unwrap_or(0) }
pub fn run() -> String { format!("{} {} {:?} {:?} {:?} {}", longest(LISTED), longest(NONE), verify(b"0\x11de"), verify(&[1]), Options { distrusted: NONE, depth: 1 }.build(&[1, 2, 3]), LISTED.len()) }
