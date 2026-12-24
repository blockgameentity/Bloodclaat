enum Inner<S> { Plain(S), Kept(S) }
struct Auto<S> { inner: Inner<S>, asked: u32 }
impl<S> Auto<S> {
    fn as_inner(&self) -> &S {
        match &self.inner { Inner::Plain(w) => w, Inner::Kept(w) => w }
    }
}
fn main() {
    let a = Auto { inner: Inner::Kept(vec![1u8, 2]), asked: 1 };
    let b: Auto<Vec<u8>> = Auto { inner: Inner::Plain(vec![4]), asked: 2 };
    println!("{} {} {}", a.as_inner().len(), b.as_inner().len(), a.asked + b.asked);
}
