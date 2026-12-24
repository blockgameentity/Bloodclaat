struct Holder<A>(A);

trait Show {
    fn show(&self) -> u64;
}

impl Show for Holder<[u32; 2]> {
    fn show(&self) -> u64 {
        (self.0[0] + self.0[1]) as u64
    }
}

impl Show for Holder<u8> {
    fn show(&self) -> u64 {
        self.0 as u64
    }
}

struct Pair<T> {
    a: T,
    b: T,
}

fn main() {
    println!("{}", Holder([5u32, 6]).show());
    println!("{}", Holder(200u8).show());
    let p = Pair { a: 7u16, b: 9 };
    println!("{} {}", p.a, p.b);
    println!("{:?}", Some(3u8));
    println!("{}", Pair { a: 1u8, b: 2 }.a);
}
