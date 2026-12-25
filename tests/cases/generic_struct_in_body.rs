use std::marker::PhantomData;

trait Visit {
    type Value;
    fn visit(self, at: u64) -> Self::Value;
}

fn gather<T: Default + std::fmt::Debug>(count: u64) -> Vec<T> {
    struct Gather<T> {
        marker: PhantomData<T>,
        count: u64,
    }
    impl<T: Default> Visit for Gather<T> {
        type Value = Vec<T>;
        fn visit(self, at: u64) -> Vec<T> {
            let mut out = Vec::new();
            for _ in at..self.count {
                out.push(T::default());
            }
            out
        }
    }
    let g = Gather { marker: PhantomData, count };
    g.visit(1)
}

fn main() {
    let a: Vec<u32> = gather(4);
    let b: Vec<String> = gather(3);
    println!("{a:?} {b:?}");
}
