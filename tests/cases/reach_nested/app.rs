//! See `dep.rs`.
use dep::Made;

fn main() {
    println!("{:?} {:?}", dep::first::Table.made(), dep::second::Table.made());
}
