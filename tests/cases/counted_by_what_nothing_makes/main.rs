//! A library's `Arc<dyn Key>` where only types that the program never makes implement it, one that holds something with a `Drop` and
//! one with a lock: the field and what reads it agree on whether it is counted.
use keys::answer;

fn main() {
    println!("{}", answer(None, &[3, 7]));
}
