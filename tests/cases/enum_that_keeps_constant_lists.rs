//! A constant list lent by an enum that a function answers.
#[derive(Clone, Debug)]
pub enum Lent {
    Text(&'static str),
    Number(u8),
    All(&'static [Lent]),
}
pub fn component(c: u8) -> Result<Lent, u8> {
    Ok(match c {
        b'%' => Lent::Text("%"),
        b'c' => Lent::All(&[Lent::Number(2), Lent::Text(" "), Lent::Number(3)]),
        _ => return Err(c),
    })
}
pub fn run() -> String {
    format!(
        "{:?} {:?} {:?}",
        component(b'c'),
        component(b'%'),
        component(b'z')
    )
}
