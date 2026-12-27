// `map`, `map_err`, `ok_or` and `ok` are Blood's own where what they make has its type written on it,
// and a `match` elsewhere: what is worked out, and in which order, is the same.
#[derive(Debug, Clone, PartialEq)]
enum Fault {
    Empty,
    Named(String),
    Number(std::num::ParseIntError),
    At { place: usize },
}

#[derive(Debug, Clone, PartialEq)]
struct Item {
    name: String,
    size: usize,
}

impl Item {
    fn new(name: String) -> Item {
        Item { size: name.len(), name }
    }
}

fn traced(log: &mut Vec<String>, what: &str) -> Fault {
    log.push(what.to_string());
    Fault::Named(what.to_string())
}

fn found(log: &mut Vec<String>, n: usize) -> Option<usize> {
    log.push(format!("found {n}"));
    if n > 0 { Some(n) } else { None }
}

fn first<'a>(name: Option<&'a [u8]>) -> Result<&'a [u8], Fault> {
    let name = name.ok_or(Fault::Named("a name".to_string()))?;
    Ok(&name[1..])
}

fn number(s: &str) -> Result<usize, Fault> {
    s.parse::<usize>().map_err(Fault::Number)
}

fn told(s: &str, at: usize) -> Result<usize, String> {
    let n = s.parse::<usize>().map_err(|e| format!("{e} at {at}"))?;
    let m = s.parse::<usize>().map_err(|_| "never".to_string())?;
    Ok(n + m)
}

fn placed(n: Option<usize>, place: usize) -> Result<usize, Fault> {
    n.ok_or(Fault::At { place })
}

fn made(name: Option<String>) -> Option<Item> {
    name.map(Item::new)
}

fn made_of(name: Result<String, Fault>) -> Result<Item, Fault> {
    name.map(|n| Item::new(n))
}

fn upper(name: Option<&str>) -> Option<String> {
    name.map(|n| n.to_uppercase())
}

fn length(name: &Option<String>) -> Option<usize> {
    name.as_ref().map(|n| n.len())
}

fn generic<T: Clone, E>(r: Result<T, E>, with: Fault) -> Result<T, Fault> {
    r.ok().ok_or(with)
}

fn counted(xs: &mut Vec<usize>, n: Option<usize>) -> Option<usize> {
    n.map(|x| {
        xs.push(x);
        xs.len()
    })
}

fn main() {
    let mut log = Vec::new();
    for n in 0..2 {
        let r = found(&mut log, n).ok_or(traced(&mut log, "eager"));
        println!("{r:?}");
        let r = found(&mut log, n).ok_or_else(|| traced(&mut log, "lazy"));
        println!("{r:?}");
    }
    println!("{log:?}");
    println!("{:?} {:?}", first(Some(b"abc")), first(None));
    println!("{:?} {:?} {:?} {:?}", number("4"), number("x"), told("5", 1), told("y", 2));
    println!("{:?} {:?}", placed(Some(1), 2), placed(None, 3));
    println!("{:?} {:?}", made(Some("ab".to_string())), made(None));
    println!("{:?} {:?}", made_of(Ok("abc".to_string())), made_of(Err(Fault::Empty)));
    println!("{:?} {:?} {:?}", upper(Some("ab")), length(&Some("abcd".to_string())), length(&None));
    println!("{:?} {:?}", generic(Ok::<_, String>(Item::new("q".to_string())), Fault::Empty), generic(Err::<u8, _>("lost".to_string()), Fault::Empty));
    let mut xs = vec![1];
    println!("{:?} {:?} {xs:?}", counted(&mut xs, Some(5)), counted(&mut Vec::new(), None));
}
