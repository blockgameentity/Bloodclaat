trait Store: Copy {
    fn double(self) -> Self;
    fn wide(self) -> u64;
}

impl Store for u32 {
    fn double(self) -> u32 {
        self * 2
    }
    fn wide(self) -> u64 {
        self as u64
    }
}

struct Slice<T: Store> {
    value: T,
}

trait Kind {
    fn twice(&self) -> u64;
    fn local(&self) -> u64;
}

impl<T: Store> Kind for Slice<T> {
    fn twice(&self) -> u64 {
        self.value.double().wide()
    }
    fn local(&self) -> u64 {
        let value = self.value;
        value.wide() * 2
    }
}

fn main() {
    let s = Slice { value: 21u32 };
    println!("{} {}", s.twice(), s.local());
}
