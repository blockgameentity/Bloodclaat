// A method without parameters that answers a `&[Self]`, which nothing lends it, as clap's
// ValueEnum::value_variants.
trait Choice: Sized + Clone + 'static {
    fn variants<'a>() -> &'a [Self];
    fn name(&self) -> String;
}

#[derive(Clone)]
enum Colour {
    Red,
    Green,
}

impl Choice for Colour {
    fn variants<'a>() -> &'a [Self] {
        &[Colour::Red, Colour::Green]
    }
    fn name(&self) -> String {
        match self {
            Colour::Red => "red".to_string(),
            Colour::Green => "green".to_string(),
        }
    }
}

fn names<T: Choice>() -> Vec<String> {
    T::variants().iter().map(|v| v.name()).collect()
}

fn main() {
    println!("{:?}", names::<Colour>());
    println!("{}", Colour::variants().len());
}
