pub struct SmallVec<T>(pub Vec<T>);

impl<T> Drop for SmallVec<T> {
    fn drop(&mut self) {}
}

pub struct IntoIter<T>(pub Vec<T>);

impl<T> Drop for IntoIter<T> {
    fn drop(&mut self) {}
}
