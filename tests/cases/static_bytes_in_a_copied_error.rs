// An error that is Copy, with bytes that are there for good one enum down, moved into the kind of another error.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pos { row: u32, col: u32 }
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Cause { Early, OneOf(u8, &'static [u8], Pos), Text(&'static str, Pos) }
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Low { Decl(Cause, Pos), Tag(Cause, Pos), Eof }
#[derive(Debug)]
enum Kind { Invalid(Low), Escape { esc: String } }
#[derive(Debug)]
pub struct High { kind: Kind }
impl High {
    pub(crate) fn invalid(error: Low) -> Self { Self { kind: Kind::Invalid(error) } }
    pub(crate) fn escape(esc: impl Into<String>) -> Self { Self { kind: Kind::Escape { esc: esc.into() } } }
}
fn expect(b: u8, of: &'static [u8], at: Pos) -> Result<u8, Cause> {
    if of.contains(&b) { Ok(b) } else { Err(Cause::OneOf(b, of, at)) }
}
fn low(n: u32) -> Result<u8, Low> {
    let at = Pos { row: n, col: n + 1 };
    match n {
        0 => Err(Low::Eof),
        1 => expect(b'x', b"<>", at).map_err(|e| Low::Decl(e, at)),
        2 => Err(Low::Tag(Cause::Text("?>", at), at)),
        3 => Err(Low::Tag(Cause::Early, at)),
        _ => expect(b'>', b"<>", at).map_err(|e| Low::Tag(e, at)),
    }
}
fn high(n: u32) -> Result<u8, High> { low(n).map_err(High::invalid) }
fn main() {
    for n in 0..5 { println!("{:?}", high(n)); }
    let e = low(1).unwrap_err();
    let kept = High::invalid(e);
    println!("{:?} {:?} {}", kept, e, e == low(1).unwrap_err());
    if let Kind::Invalid(Low::Decl(Cause::OneOf(b, of, _), _)) = &kept.kind { println!("{b} {}", of.len()); }
    println!("{:?}", High::escape("&x"));
}
