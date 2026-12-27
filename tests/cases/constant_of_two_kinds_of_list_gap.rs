//@ gap: a lent list given for a type parameter whose trait has no impl in Blood for it
// A constant that `&[u8]` and `Vec<T>` say differently, asked for through the type argument of a struct.
trait Listed {
    const AS: u8;
}

impl Listed for &'_ [u8] {
    const AS: u8 = 1;
}

impl<T> Listed for Vec<T> {
    const AS: u8 = 2;
}

struct Held<T> {
    inner: T,
}

impl<T: Listed> Held<T> {
    fn listed(&self) -> u8 {
        T::AS
    }
}

fn main() {
    let (lent, own) = (Held { inner: &[1u8, 2][..] }, Held { inner: vec![3u8] });
    println!("{} {} {} {}", lent.listed(), lent.inner.len(), own.listed(), own.inner.len());
}
