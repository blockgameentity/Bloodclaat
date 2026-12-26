// Traits of the program for `Result` and `Option` of any `T`, that turn one inside out and hand on
// what it held.
#[derive(Debug)]
enum Error {
    NoRows,
    Other(String),
}

trait Optional<T> {
    fn optional(self) -> Result<Option<T>, Error>;
}

impl<T> Optional<T> for Result<T, Error> {
    fn optional(self) -> Result<Option<T>, Error> {
        match self {
            Ok(value) => Ok(Some(value)),
            Err(Error::NoRows) => Ok(None),
            Err(e) => Err(e),
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct Span(usize, usize);

#[derive(Debug)]
struct Spanned<T> {
    value: T,
    span: Span,
}

trait OptionExt<T> {
    fn turned(self) -> Spanned<Option<T>>;
}

impl<T> OptionExt<T> for Option<Spanned<T>> {
    fn turned(self) -> Spanned<Option<T>> {
        match self {
            Some(spanned) => Spanned { value: Some(spanned.value), span: spanned.span },
            None => Spanned { value: None, span: Span(0, 0) },
        }
    }
}

trait Making {
    type Output;
    fn make(from: Self::Output) -> Self;
    fn seen(&self) -> &Self::Output;
}

impl<T: Clone> Making for Spanned<T> {
    type Output = Spanned<T>;
    fn make(from: Spanned<T>) -> Self {
        from
    }
    fn seen(&self) -> &Spanned<T> {
        self
    }
}

fn row(n: i32) -> Result<i32, Error> {
    match n {
        0 => Err(Error::NoRows),
        1 => Err(Error::Other("broken".to_string())),
        _ => Ok(n),
    }
}

fn main() {
    for n in 0..3 {
        println!("{:?}", row(n).optional());
        println!("{:?}", row(n).map(|n| vec![format!("{n}")]).optional());
    }
    println!("{:?}", Some(Spanned { value: "text".to_string(), span: Span(1, 2) }).turned());
    println!("{:?}", Spanned::make(Spanned { value: vec![1, 2], span: Span(3, 4) }).seen().value);
    println!("{:?}", None::<Spanned<u8>>.turned());
}
