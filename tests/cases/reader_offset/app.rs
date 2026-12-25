use gimli::read::moved;

fn main() {
    println!("{} {}", moved::<usize>(40, 2), moved::<u64>(40, 2));
    println!("{} {}", moved::<usize>(u64::MAX, 2), moved::<u64>(u64::MAX, 2));
}
