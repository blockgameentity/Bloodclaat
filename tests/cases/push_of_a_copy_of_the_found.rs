// push(..?.clone()) of what an iterator over lent texts gives, as arguments are read.
use std::error::Error;
fn read(args: &[String]) -> Result<(String, Vec<String>), Box<dyn Error>> {
    let mut a = args.iter();
    let (mut from, mut flows) = ("main".to_string(), vec![]);
    while let Some(v) = a.next() {
        match v.as_str() {
            "--from" => from = a.next().ok_or("missing --from")?.clone(),
            "--flow" => flows.push(a.next().ok_or("missing --flow")?.clone()),
            "--also" => flows.push(a.next().ok_or_else(|| format!("missing {v}"))?.clone()),
            _ => return Err("unexpected".into()),
        }
    }
    Ok((from, flows))
}
fn main() {
    let args: Vec<String> = ["--from", "x", "--flow", "one", "--also", "two"].iter().map(|s| s.to_string()).collect();
    println!("{:?}", read(&args).unwrap());
    println!("{}", read(&args[..5]).unwrap_err());
    println!("{}", read(&args[..3]).unwrap_err());
}
