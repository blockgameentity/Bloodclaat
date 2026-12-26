// `context` on text taken out of a list by its place, and stepped to by an iterator over one.
use anyhow::{Context, Result, bail};

fn pools(args: &[String]) -> Result<usize> {
    let name = args.get(0).context("pools FILE")?;
    Ok(name.len())
}

fn parse(args: &[String]) -> Result<(String, i64)> {
    let mut from = "main";
    let mut limit = 7;
    let mut a = args.iter().map(String::as_str);
    while let Some(v) = a.next() {
        match v {
            "--from" => from = a.next().context("missing --from")?,
            "--limit" => limit = a.next().context("missing limit")?.parse()?,
            _ => bail!("unknown {v}"),
        }
    }
    Ok((from.to_owned(), limit))
}

fn last(args: &[String]) -> Result<&str> {
    let one = args.last().with_context(|| format!("none of {}", args.len()))?;
    Ok(one)
}

fn main() {
    let lists: [&[&str]; 6] = [&[], &["--from"], &["--from", "x", "--limit", "3"], &["--limit"], &["--limit", "x"], &["what"]];
    for list in lists {
        let args: Vec<String> = list.iter().map(|s| s.to_string()).collect();
        println!("{:?}", pools(&args).map_err(|e| e.to_string()));
        println!("{:?}", parse(&args).map_err(|e| e.to_string()));
        println!("{:?}", last(&args).map_err(|e| e.to_string()));
    }
    println!("{}", std::env::var("NO_SUCH_VARIABLE_HERE").unwrap_err());
}
