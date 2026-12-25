// Methods of an `impl` inside a function that a macro of another crate writes, as serde's
// `forward_to_deserialize_any!` in `missing_field`: a required list left out of the input reaches one.

#[derive(Debug)]
struct Problem(&'static str);

impl source::Fail for Problem {
    fn missing(name: &'static str) -> Problem {
        Problem(name)
    }
}

fn main() {
    let a: Result<u32, Problem> = back::missing_field("tags");
    println!("{a:?}");
}
