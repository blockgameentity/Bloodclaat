// A trait of another crate whose method keeps an argument, called and reached through a bound here.
use acc::Accumulate;

fn twice<C: Accumulate<u32>>(mut out: C) -> C {
    out.accumulate(1);
    out.accumulate(2);
    out
}

fn main() {
    let mut list: Vec<u32> = Vec::new();
    list.accumulate(0);
    println!("{:?} {:?}", list, twice(Vec::new()));
}
