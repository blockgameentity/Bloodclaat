//@ gap: a slice behind a `&mut` pointed elsewhere
//! Another slice put where a `&mut` points would have to lend the caller what it lends.
fn point<'a>(input: &mut &'a [u8], to: &'a [u8]) {
    *input = to;
}

fn main() {
    println!("made");
}
