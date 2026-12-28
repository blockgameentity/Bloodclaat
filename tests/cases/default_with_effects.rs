// A `Default` that writes a line, of a struct that lends bytes, by the name of its type: a function of its own, as a trait's
// method is pure in Blood.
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
