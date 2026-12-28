// Lists written out in values that borrow, which last as long as the program: of bytes written as numbers, and empty ones.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Input<'a> {
    value: &'a [u8],
    at: usize,
}
fn oid() -> Input<'static> {
    Input {
        value: &[43, 6, 1],
        at: 0,
    }
}
fn empty<'a>() -> Input<'a> {
    Input { value: &[], at: 2 }
}
fn checked(xs: &[u8]) -> Result<Input<'_>, Input<'static>> {
    match xs.len() {
        0 => Err(Input {
            value: &[4, 2],
            at: 1,
        }),
        1 => return Ok(empty()),
        _ => Ok(Input { value: xs, at: 3 }),
    }
}
fn main() {
    let bytes = vec![7, 8];
    println!("{:?} {:?}", oid(), empty());
    println!(
        "{:?} {:?} {:?}",
        checked(&bytes),
        checked(&bytes[1..]),
        checked(&[])
    );
}
