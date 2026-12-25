fn next_parsed<'a, T: std::str::FromStr, I: Iterator<Item = &'a str>>(iter: &mut I) -> Result<T, String> {
    iter.next()
        .ok_or_else(|| "short".to_owned())?
        .parse::<T>()
        .map_err(|_| "bad".to_owned())
}

fn pair<'a, I: Iterator<Item = &'a str>>(iter: &mut I) -> Result<(u8, u8), String> {
    let mut sub = iter.next().ok_or_else(|| "short".to_owned())?.split(':');
    let first = next_parsed::<u8, _>(&mut sub)?;
    if let Ok(second) = next_parsed::<u8, _>(&mut sub) {
        Ok((first, second))
    } else {
        Ok((first, 1))
    }
}

fn read(s: &str) -> Result<String, String> {
    let mut split = s.split(';');
    let y = next_parsed::<u16, _>(&mut split)?;
    let (a, b) = pair(&mut split)?;
    let (c, d) = pair(&mut split)?;
    let rest: Vec<&str> = split.collect();
    Ok(format!("{y} {a} {b} {c} {d} {}", rest.join("+")))
}

fn main() {
    for s in ["7;3:2;4;x;y", "7;3", "z"] {
        println!("{:?}", read(s));
    }
}
