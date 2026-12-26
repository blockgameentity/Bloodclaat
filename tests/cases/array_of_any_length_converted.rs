// An `impl From` over a parameter bounded by `Into`, one over any list of such items, and one over an
// array of any length that calls it, as clap's `PossibleValue`, `PossibleValuesParser` and `ValueParser`.
struct Name(String);
impl From<&str> for Name {
    fn from(s: &str) -> Self { Name(s.to_string()) }
}

enum Predicate {
    Present,
    Equals(Name),
}
impl<S: Into<Name>> From<S> for Predicate {
    fn from(other: S) -> Self { Self::Equals(other.into()) }
}

struct Possible {
    name: Name,
}
impl Possible {
    fn new(n: impl Into<Name>) -> Self { Possible { name: n.into() } }
}
impl<S: Into<Name>> From<S> for Possible {
    fn from(s: S) -> Self { Self::new(s) }
}

struct Values(Vec<Possible>);
impl<I, T> From<I> for Values
where
    I: IntoIterator<Item = T>,
    T: Into<Possible>,
{
    fn from(values: I) -> Self { Self(values.into_iter().map(|t| t.into()).collect()) }
}

struct Parser(Values);
impl<P, const C: usize> From<[P; C]> for Parser
where
    P: Into<Possible>,
{
    fn from(values: [P; C]) -> Self {
        let inner = Values::from(values);
        Self(inner)
    }
}

fn show(p: &Predicate) {
    match p {
        Predicate::Present => println!("present"),
        Predicate::Equals(n) => println!("equals {}", n.0),
    }
}

fn main() {
    show(&Predicate::from("x"));
    let p: Predicate = "y".into();
    show(&p);
    show(&Predicate::Present);
    let one = Possible::from("one");
    println!("{}", one.name.0);
    let parser = Parser::from(["a", "b"]);
    for v in &(parser.0).0 {
        println!("{}", v.name.0);
    }
    let parser: Parser = ["c", "d", "e"].into();
    println!("{}", (parser.0).0.len());
    let values = Values::from(vec!["f"]);
    println!("{}", values.0[0].name.0);
    let owned = Parser::from([Name("g".to_string())]);
    println!("{}", (owned.0).0[0].name.0);
}
