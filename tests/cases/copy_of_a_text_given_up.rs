// A Copy struct that holds a `&'static str`, given by value to a generic function and used again.
#[derive(Clone, Copy, Debug)]
struct Rejected(&'static str);

#[derive(Debug, PartialEq)]
struct Unspecified;

fn erase<T>(_: T) -> Unspecified {
    Unspecified
}

fn both<T>(a: T, b: T) -> (T, T) {
    (b, a)
}

impl From<Rejected> for Unspecified {
    fn from(source: Rejected) -> Self {
        erase(source)
    }
}

fn check(n: u8) -> Result<u8, Rejected> {
    if n > 3 { Err(Rejected("TooLarge")) } else { Ok(n) }
}

fn run(n: u8) -> Result<u8, Unspecified> {
    let n = check(n)?;
    Ok(n + 1)
}

fn main() {
    println!("{:?} {:?}", run(1), run(9));
    let one = Rejected("one");
    let (a, b) = both(one, Rejected("two"));
    println!("{a:?} {b:?} {one:?}");
}
