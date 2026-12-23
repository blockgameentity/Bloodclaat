trait IntoParts<D> {
    fn into_parts(self) -> D;
}

trait Split<A, B> {
    fn split(self) -> (A, B);
}

struct Holder<A> {
    held: A,
}

impl<A> IntoParts<Holder<A>> for Holder<A> {
    fn into_parts(self) -> Holder<A> {
        self
    }
}

impl<A, B> Split<A, B> for (A, B) {
    fn split(self) -> (A, B) {
        self
    }
}

pub fn run() -> String {
    let h = Holder { held: 3u32 }.into_parts();
    let (a, b) = ("x".to_string(), 7).split();
    format!("{} {a} {b}", h.held)
}
