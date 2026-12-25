fn next_parsed<T: std::str::FromStr>(iter: &mut dyn Iterator<Item = &str>) -> Result<T, String> {
    iter.next()
        .ok_or_else(|| "short".to_owned())?
        .parse::<T>()
        .map_err(|_| "bad".to_owned())
}

fn pair(iter: &mut dyn Iterator<Item = &str>) -> Result<(u8, u8), String> {
    let mut sub = iter.next().ok_or_else(|| "short".to_owned())?.split(':');
    let first = next_parsed::<u8>(&mut sub)?;
    if let Ok(second) = next_parsed::<u8>(&mut sub) {
        Ok((first, second))
    } else {
        Ok((first, 1))
    }
}

fn head(iter: &mut dyn Iterator<Item = &str>) -> Result<u16, String> {
    let first = next_parsed::<u16>(iter)?;
    Ok(first * 10 + next_parsed::<u16>(iter).unwrap_or(0))
}

fn read(s: &str) -> Result<String, String> {
    let mut split = s.split(';');
    let y = next_parsed::<u16>(&mut split)?;
    let (a, b) = pair(&mut split)?;
    let (c, d) = pair(&mut split)?;
    let e = head(&mut split).unwrap_or(9);
    let rest: Vec<&str> = split.collect();
    Ok(format!("{y} {a} {b} {c} {d} {e} {}", rest.join("+")))
}

fn main() {
    for s in ["7;3:2;4;5;6;x;y", "7;3", "z"] {
        println!("{:?}", read(s));
    }
}
