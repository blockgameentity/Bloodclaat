//@ gap: first: lists that hold views, each made into a value that holds them
// A list of lists whose items hold views, each made into one value, as time's format descriptions of `[first ..]`.
#[derive(Clone, Debug)]
enum Lent<'a> {
    Text(&'a str),
    Owned(Vec<Lent<'a>>),
}
fn all<'a>(items: Vec<Lent<'a>>) -> Lent<'a> {
    Lent::Owned(items)
}
fn first<'a>(value: Vec<Vec<Lent<'a>>>) -> Result<Lent<'a>, u8> {
    Ok(Lent::Owned(value.into_iter().map(all).collect()))
}
fn main() {
    println!(
        "{:?}",
        first(vec![
            vec![Lent::Text("a")],
            vec![Lent::Text("b"), Lent::Text("c")]
        ])
    );
}
