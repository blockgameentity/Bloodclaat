//@ gap: Mapped as dyn
// `Box<dyn Body>` of a type whose `impl Body` is over a function of the program that it holds by its name: the
// block is a gap, so the enum behind the dyn has no variant for the type. The other body stays one.
trait Body {
    type Error;
    fn next(&mut self) -> Result<u32, Self::Error>;
    fn left(&self) -> u32;
}

struct Counted(u32);

impl Body for Counted {
    type Error = String;
    fn next(&mut self) -> Result<u32, String> {
        self.0 += 1;
        if self.0 > 2 { Err("over".to_string()) } else { Ok(self.0) }
    }
    fn left(&self) -> u32 {
        2 - self.0
    }
}

struct Short;

impl Body for Short {
    type Error = &'static str;
    fn next(&mut self) -> Result<u32, &'static str> {
        Err("short")
    }
    fn left(&self) -> u32 {
        0
    }
}

struct Mapped<B, F> {
    inner: B,
    f: F,
}

impl<B, F, E> Body for Mapped<B, F>
where
    B: Body,
    F: FnMut(B::Error) -> E,
{
    type Error = E;
    fn next(&mut self) -> Result<u32, E> {
        match self.inner.next() {
            Ok(n) => Ok(n),
            Err(e) => Err((self.f)(e)),
        }
    }
    fn left(&self) -> u32 {
        self.inner.left()
    }
}

fn mapped<B, F>(inner: B, f: F) -> Mapped<B, F> {
    Mapped { inner, f }
}

fn owned(e: &'static str) -> String {
    e.to_string()
}

fn boxed<B: Body<Error = String> + 'static>(body: B) -> Box<dyn Body<Error = String>> {
    Box::new(body)
}

fn main() {
    let mut plain: Box<dyn Body<Error = String>> = Box::new(Counted(0));
    println!("{} {:?}", plain.left(), plain.next());
    let mut other = boxed(mapped(Short, owned));
    println!("{} {:?}", other.left(), other.next());
}
