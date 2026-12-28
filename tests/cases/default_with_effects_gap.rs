//@ gap: effects in a trait method, which Blood keeps pure
// A `Default` that writes a line, of a struct that lends bytes: Blood has the method pure, so it only stops. That it lends
// nothing is not said in an `impl`, which is held to what its trait says.
pub struct Part<'a> {
    pub bytes: &'a [u8],
    pub at: usize,
}

impl Default for Part<'_> {
    fn default() -> Self {
        println!("made");
        Part { bytes: &[], at: 1 }
    }
}

fn main() {
    let part = Part::default();
    println!("{} {}", part.bytes.len(), part.at);
}
