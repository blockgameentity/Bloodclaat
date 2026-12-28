// Lists put together by `collect`, with a closure, a filter, a `?`, over what is lent and what is given away, and `extend` with a
// list of a few; and those that stay loops: a closure that counts, one of several steps, a list that asks itself.
use std::cell::Cell;
use std::collections::BTreeMap;

fn quote(s: &str) -> String {
    format!("'{s}'")
}

fn quoted(args: &[String]) -> Vec<String> {
    let quoted: Vec<String> = args.iter().map(|a| quote(a)).collect();
    quoted
}

fn numbers(text: &str) -> Vec<u64> {
    let nums: Vec<u64> = text.split(' ').filter_map(|n| n.parse().ok()).collect();
    nums
}

fn all(text: &str) -> Result<Vec<u8>, std::num::ParseIntError> {
    text.split('-').map(|b| u8::from_str_radix(b, 16)).collect()
}

fn long(args: Vec<String>, least: usize) -> Vec<String> {
    let args: Vec<String> = args.into_iter().filter(|a| a.len() > least).collect();
    args
}

fn ends(pairs: &[(String, u8)]) -> Vec<(u8, String)> {
    let turned = pairs.iter().map(|(name, n)| (*n, name.clone())).collect::<Vec<_>>();
    turned
}

fn keys(map: &BTreeMap<String, u8>) -> String {
    let known: Vec<&str> = map.keys().map(String::as_str).collect();
    known.join(", ")
}

fn command(ping: Option<&String>, boot: bool) -> Vec<String> {
    let mut args = vec!["deploy".to_owned()];
    if boot {
        args.push("--boot".into());
    }
    if let Some(p) = ping {
        args.extend(["--ping".into(), p.clone()]);
    }
    args.extend([args.len().to_string()]);
    args.extend(["a, b".to_owned(), quote("[c]"), "}".into()]);
    args
}

fn counted(count: &Cell<u32>, args: &[u32]) -> Vec<u32> {
    let mut seen = 0;
    let out: Vec<u32> = args
        .iter()
        .map(|a| {
            seen += a;
            count.set(count.get() + 1);
            seen * 10 + count.get()
        })
        .collect();
    out
}

fn main() {
    let args = ["one", "it is", ""].map(str::to_owned);
    println!("{:?}", quoted(&args));
    println!("{:?} {:?}", numbers("1 x 22 -3 4"), numbers(""));
    println!("{:?} {:?}", all("0a-ff-7"), all("1-zz-2"));
    println!("{:?}", long(args.to_vec(), 3));
    println!("{:?}", ends(&[("a".to_owned(), 1), ("b".to_owned(), 2)]));
    println!("{}", keys(&BTreeMap::from([("x".to_owned(), 1), ("y".to_owned(), 2)])));
    println!("{:?} {:?}", command(Some(&args[0]), true), command(None, false));
    let count = Cell::new(0);
    println!("{:?} {}", counted(&count, &[1, 2, 3]), count.get());
    let squares: Vec<u64> = (1..5u64).map(|n| n * n).filter(|n| n % 2 == 0).collect();
    println!("{squares:?}");
}
