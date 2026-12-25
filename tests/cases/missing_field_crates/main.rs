// A generic tuple struct declared in a function of one crate, implementing a trait of another with an
// associated type of its parameter and generic methods, as serde's `missing_field`.

#[derive(Debug)]
struct Problem(&'static str);

impl source::Fail for Problem {
    fn missing(name: &'static str) -> Problem {
        Problem(name)
    }
}

fn main() {
    let a: Result<u32, Problem> = back::missing_field("count");
    let b: Result<bool, Problem> = back::missing_field("note");
    println!("{a:?} {b:?}");
}
