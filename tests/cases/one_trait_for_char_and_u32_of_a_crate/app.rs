//! Generic functions of another crate given `char` or `u32`, which that crate's trait tells apart, also through a
//! generic function of this one.
use packed::{named, turned, width, width_through, List, Packed, Trie};

fn twice<T: Packed + PartialEq>(x: T) -> (T, usize) { (turned(turned(x)), width_through::<T>() + width::<T>()) }
fn longest<T: Packed>(lists: &[List<T>]) -> usize { lists.iter().map(|l| l.bytes()).max().unwrap_or(0) }

fn main() {
    println!("{} {} {} {}", width::<char>(), width::<u32>(), named('b'), named(9u32));
    println!("{:?} {:?}", twice('é'), twice(0xff00_0001u32));
    let ints = [List::new(&[1u32, 0xff00_0002]), List::new(&[3u32])];
    let chars = [List::new(&['a', 'b', 'ü'])];
    println!("{} {} {} {}", longest(&ints), longest(&chars), ints[0] == ints[1], chars[0] == chars[0]);
    let trie = Trie { data: List::new(&[4u32, 0xff00_0002]), fallback: 0xfe00_0000 };
    println!("{:#x} {:#x} {:?}", trie.get(1), trie.get(2), chars[0].get(2));
}
