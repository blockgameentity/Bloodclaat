// Arrays and tuples given to what knows them by `T: Debug` only: Blood has an impl for one length at a time.
use std::fmt::Debug;

trait Size {
    type Array: AsRef<[u8]> + Clone + Debug;
    fn made(first: u8) -> Self::Array;
}

#[derive(Debug)]
struct Four;

impl Size for Four {
    type Array = [u8; 4];
    fn made(first: u8) -> [u8; 4] {
        [first; 4]
    }
}

#[derive(Debug)]
struct Held<S: Size> {
    bytes: S::Array,
    at: usize,
}

#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: i32,
}

fn show<T: Debug>(t: T) -> String {
    format!("<{t:?}>")
}

fn show_made<S: Size>(first: u8) -> String {
    show(S::made(first))
}

fn show_twice<T: Debug + Clone>(t: T) -> String {
    show([t.clone(), t])
}

fn main() {
    println!("{}", show([1u8, 2, 3, 4]));
    println!("{}", show(Some([1u8, 2])));
    println!("{}", show(vec![[1u8, 2]]));
    println!("{}", show(([1u32, 2], "a")));
    println!("{}", show([[Point { x: 1 }], [Point { x: -2 }]]));
    println!("{} {}", show((5u8,)), show(((), [(1u8,)])));
    println!("{}", show_made::<Four>(7));
    println!("{}", show_twice((1u8, "b", 2.5f64)));
    let h = Held::<Four> { bytes: Four::made(2), at: 1 };
    println!("{h:?} {}", h.bytes.as_ref().len());
    println!("{h:#?}");
    println!("{}", show(h));
}
