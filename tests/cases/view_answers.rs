// winnow's shapes: a view answered through a trait, by text and by what holds bytes.
trait AsB {
    fn as_b(&self) -> &[u8];
}

impl AsB for str {
    fn as_b(&self) -> &[u8] {
        self.as_bytes()
    }
}

struct Held<'i>(&'i [u8]);

impl<'i> AsB for Held<'i> {
    fn as_b(&self) -> &[u8] {
        self.0
    }
}

struct Loc<I> {
    input: I,
}

impl<I: AsB> AsB for Loc<I> {
    fn as_b(&self) -> &[u8] {
        self.input.as_b()
    }
}

struct Caseless<T>(T);

impl Caseless<&str> {
    fn as_bytes(&self) -> Caseless<&[u8]> {
        Caseless(self.0.as_bytes())
    }
}

fn main() {
    println!("{:?}", "abc".as_b());
    println!("{:?}", Loc { input: Held(b"de") }.as_b());
    println!("{:?}", Caseless("x").as_bytes().0);
}
