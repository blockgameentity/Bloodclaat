//@ gap: a value answered as a list of one that is lent
// A list kept in place while it is short, as num-bigint's `BigDigits`.
enum Digits {
    One(u64),
    Many(Vec<u64>),
}
impl std::ops::Deref for Digits {
    type Target = [u64];
    fn deref(&self) -> &[u64] {
        match self {
            Digits::One(x) => std::slice::from_ref(x),
            Digits::Many(xs) => xs,
        }
    }
}
fn main() {
    println!(
        "{:?} {:?}",
        &Digits::One(3)[..],
        &Digits::Many(vec![1, 2])[..]
    );
}
