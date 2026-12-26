//! An `eq` over two parameters, one compared with the other, is copied for the types it is given.
struct Slice<K>(Vec<K>);
impl<K, K2> PartialEq<Slice<K2>> for Slice<K>
where
    K: PartialEq<K2>,
{
    fn eq(&self, other: &Slice<K2>) -> bool {
        self.0.len() == other.0.len() && self.0.iter().zip(&other.0).all(|(a, b)| a == b)
    }
}

fn main() {
    let a = Slice(vec!["x".to_string()]);
    let b = Slice(vec!["x"]);
    println!("{} {}", a == b, a != b);
    println!("{} {}", a == Slice(vec!["y"]), a != Slice(vec!["y"]));
    println!("{} {}", b == Slice(vec!["x", "x"]), Slice(vec![1u8, 2]) == Slice(vec![1u8, 2]));
}
