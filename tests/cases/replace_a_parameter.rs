// std::mem::replace, Option::take and as_mut on a value of a type parameter, as flate2's zio::Writer
// and BufReader::reset: Blood asks std.Storable of the parameter for its own replace.
struct Held<T> {
    inner: T,
    spare: Option<T>,
}

impl<T: Clone + std::fmt::Display> Held<T> {
    fn reset(&mut self, inner: T) -> T {
        std::mem::replace(&mut self.inner, inner)
    }

    fn take_spare(&mut self) -> Option<T> {
        self.spare.take()
    }

    fn put_spare(&mut self, value: T) -> T {
        let old = self.spare.take().unwrap();
        let before = std::mem::replace(&mut self.inner, value);
        self.spare = Some(before);
        old
    }

    fn show(&mut self) -> String {
        match self.spare.as_mut().map(|s| format!("<{s}>")) {
            Some(text) => format!("{} {}", self.inner, text),
            None => format!("{} -", self.inner),
        }
    }
}

fn main() {
    let mut n = Held { inner: 1u64, spare: Some(2u64) };
    println!("{} {}", n.reset(5), n.show());
    println!("{} {}", n.put_spare(7), n.show());
    println!("{:?} {}", n.take_spare(), n.show());
    let mut s = Held { inner: String::from("a"), spare: None };
    println!("{} {}", s.reset(String::from("b")), s.show());
    println!("{:?} {}", s.take_spare(), s.show());
}
