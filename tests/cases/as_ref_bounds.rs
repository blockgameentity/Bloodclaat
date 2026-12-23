// What a bound of `AsRef` or `AsMut` answers, in generic functions and on the std types that hold
// the value asked for.
fn count<T: AsRef<str>>(x: T) -> usize {
    x.as_ref().len()
}
fn path(p: impl AsRef<std::path::Path>) -> String {
    p.as_ref().display().to_string()
}
struct Bits<S> {
    storage: S,
}
impl<S: AsRef<[u8]> + AsMut<[u8]>> Bits<S> {
    fn get(&self, i: usize) -> u8 {
        debug_assert!(i < self.storage.as_ref().len());
        let b = self.storage.as_ref()[i];
        b
    }
    fn set(&mut self, i: usize, v: u8) {
        self.storage.as_mut()[i] = v;
    }
}
struct Held<T> {
    inner: T,
}
impl<T: AsRef<[u8]>> Held<T> {
    fn all(&self) -> Vec<u8> {
        self.inner.as_ref().to_vec()
    }
}
struct Point {
    x: u32,
}
fn held(c: std::borrow::Cow<str>, b: Box<Point>, a: std::sync::Arc<str>, p: std::path::PathBuf, o: std::ffi::OsString) {
    let q: &Point = b.as_ref();
    let s: &str = c.as_ref();
    let t: &str = a.as_ref();
    let d: &std::path::Path = p.as_ref();
    let e: &std::ffi::OsStr = o.as_ref();
    println!("{} {s} {t} {} {}", q.x, d.display(), e.len());
}
fn main() {
    held("cow".into(), Box::new(Point { x: 3 }), "arc".into(), "a/b".into(), "os".into());
    println!("{} {}", count("ab"), count(String::from("abc")));
    println!("{}", path("x/y"));
    let mut b = Bits { storage: [1u8, 2, 3] };
    b.set(1, 9);
    println!("{}", b.get(1));
    let h = Held { inner: vec![4u8, 5] };
    let k = Held { inner: [6u8] };
    println!("{:?} {:?}", h.all(), k.all());
}
