pub trait Accumulate<T>: Sized {
    fn accumulate(&mut self, acc: T);
}

impl<T> Accumulate<T> for Vec<T> {
    fn accumulate(&mut self, acc: T) {
        self.push(acc);
    }
}
