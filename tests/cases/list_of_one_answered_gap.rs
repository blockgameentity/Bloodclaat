//@ gap: a value answered as a list of one that is lent
// A list kept in place while it is short, as num-bigint's `BigDigits`.
enum Digits {
    One(u64),
    Many(Vec<u64>),
}
impl Digits {
    fn list(&self) -> &[u64] {
        match self {
            Digits::One(x) => std::slice::from_ref(x),
            Digits::Many(xs) => xs,
        }
    }
}
fn main() {
    println!(
        "{:?} {:?}",
        Digits::One(3).list(),
        Digits::Many(vec![1, 2]).list()
    );
}
