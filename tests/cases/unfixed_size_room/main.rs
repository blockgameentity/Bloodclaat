// The room is only asked for, so none is; the generic function itself stays a gap.
//@ gap-beside: size_of of E/#0, whose layout Rust does not fix
#[derive(Clone, Debug)]
pub struct Word {
    text: String,
    at: u32,
}

fn main() {
    let words = [Word { text: "one".to_string(), at: 1 }, Word { text: "two".to_string(), at: 2 }];
    println!("{:?}", source::gather(&words));
}
