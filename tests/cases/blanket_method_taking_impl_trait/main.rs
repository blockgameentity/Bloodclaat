//! A blanket of another crate over types that this one has a macro write.
use digesting::Digest;

digesting::summing!(Sum, |b| u64::from(b));
digesting::summing!(Count, |_| 1);

pub fn run() -> String {
    let mut sum = Sum::default().chain_update("ab").chain_update(b"c");
    sum.update(vec![1u8, 2]);
    let count = Count::new_with_prefix(String::from("four")).chain_update("x");
    let mut own = digesting::Own::new_with_prefix("a").chain_update(vec![1u8]);
    own.update(b"b");
    format!("{} {} {}", sum.total_of(), count.total_of(), own.total_of())
}
