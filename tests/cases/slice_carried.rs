//! A slice carried from round to round, taken each time from what a callee answers, and handed back:
//! the list parsers of x11rb.

struct Name {
    text: Vec<u8>,
}

fn one(data: &[u8]) -> Result<(Name, &[u8]), u8> {
    match data.first() {
        Some(&first) => Ok((Name { text: vec![first] }, &data[1..])),
        None => Err(1),
    }
}

fn list(data: &[u8], n: usize) -> Result<(Vec<Name>, &[u8]), u8> {
    let mut remaining = data;
    let mut result = Vec::with_capacity(n);
    for _ in 0..n {
        let (entry, new_remaining) = one(remaining)?;
        result.push(entry);
        remaining = new_remaining;
    }
    Ok((result, remaining))
}

fn second(data: &[u8]) -> Result<(u8, &[u8]), u8> {
    let mut remaining = data;
    let (_, new_remaining) = one(remaining)?;
    remaining = new_remaining;
    let (found, rest) = one(remaining)?;
    Ok((found.text[0], rest))
}

fn main() {
    let data = vec![5u8, 6, 7, 8];
    match list(&data, 3) {
        Ok((names, rest)) => println!("{} {} {}", names.len(), names[2].text[0], rest.len()),
        Err(e) => println!("{e}"),
    }
    match second(&data) {
        Ok((first, rest)) => println!("{first} {rest:?}"),
        Err(e) => println!("{e}"),
    }
}
