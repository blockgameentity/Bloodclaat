//@ gap: a body in the dump that no item stands for
// rustdoc sets `doc`, so what is only there without it is in no item of its JSON, while the
// compiler's dump has its body. It is a named gap, not a function that is simply not there.
#[cfg(not(doc))]
fn not_in_the_docs(x: u64) -> u64 {
    x + 1
}

fn main() {
    println!("{}", 2u64);
}
