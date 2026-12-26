// Text of the source that holds control characters: the translator marks its own with them.

/// The first limit  a number.
pub const FIRST: u32 = 3;

/// The second  the same.
pub const SECOND: u32 = FIRST;

/// The third  and  and  the same.
pub const THIRD: u32 = SECOND;

fn main() {
    // A comment  with one.
    let text = "a  b  c ";
    // And  another.
    println!("{} {} {}", text.len(), FIRST, SECOND);
    let list = [
        1, // one  here
        2, // two 
        3, //  three 
    ];
    println!("{} {:?}", THIRD, list);
    println!("x  {}  y ", 1);
}
