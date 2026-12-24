// An `impl Into` within another's bounds that is never converted, so no copy is written for it:
// the parameter stays, and is named as the signature has it.
#[derive(Debug, Clone)]
struct Id(String);

fn how_many(ns: impl IntoIterator<Item = impl Into<Id>> + Clone) -> usize {
    ns.clone().into_iter().count() + ns.into_iter().count()
}

fn main() {
    let id = Id("x".to_string());
    println!("{}", how_many([id]).min(2));
    let none: Vec<Id> = Vec::new();
    println!("{}", how_many(none));
}
