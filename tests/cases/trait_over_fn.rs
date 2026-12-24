// A trait implemented for every function of a shape, met by a `fn` pointer type given as a type
// argument, in a value that is then kept as `dyn`.
trait Make {
    type Out;
    fn make(&self) -> Self::Out;
}

impl<F, R> Make for F
where
    F: Fn() -> R,
{
    type Out = R;
    fn make(&self) -> R {
        self()
    }
}

trait Run {
    fn run(&self) -> u64;
}

struct Holder<M> {
    maker: M,
}

impl<M> Run for Holder<M>
where
    M: Make<Out = u64>,
{
    fn run(&self) -> u64 {
        self.maker.make() + 1
    }
}

fn seven() -> u64 {
    7
}

fn twenty() -> u64 {
    20
}

fn holder(maker: fn() -> u64) -> Holder<fn() -> u64> {
    Holder { maker }
}

// A result whose type has a path, which the pointer type is named by too.
struct Tag {
    number: u64,
}

struct Tagged<M> {
    maker: M,
}

impl<M> Run for Tagged<M>
where
    M: Make<Out = Tag>,
{
    fn run(&self) -> u64 {
        self.maker.make().number
    }
}

fn tag() -> Tag {
    Tag { number: 5 }
}

fn tagged(maker: fn() -> Tag) -> Tagged<fn() -> Tag> {
    Tagged { maker }
}

fn main() {
    let all: Vec<Box<dyn Run>> = vec![Box::new(holder(seven)), Box::new(holder(twenty)), Box::new(tagged(tag))];
    for one in &all {
        println!("{}", one.run());
    }
}
