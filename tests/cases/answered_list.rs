const ROWS: &[(&str, &[(u8, u8)])] = &[("one", &[(1, 2)]), ("two", &[(3, 4), (5, 6)]), ("three", &[])];

type Row = &'static [(u8, u8)];

fn upto(name: &str) -> Result<impl Iterator<Item = Row>, String> {
    fn imp(name: &str) -> Result<impl Iterator<Item = Row>, String> {
        match ROWS.iter().position(|&(n, _)| name == n) {
            None => Err(format!("no {name}")),
            Some(i) => Ok(ROWS[..=i].iter().map(|&(_, row)| row)),
        }
    }
    imp(name)
}

fn none(_: &str) -> Result<impl Iterator<Item = u8>, String> {
    Err::<std::option::IntoIter<u8>, _>("nothing".to_string())
}

fn total(name: &str) -> Result<u32, String> {
    let mut sum = 0;
    for row in upto(name)? {
        for (a, b) in row {
            sum += u32::from(*a) * 10 + u32::from(*b);
        }
    }
    for x in none(name).into_iter().flatten() {
        sum += u32::from(x);
    }
    Ok(sum)
}

fn main() {
    for name in ["one", "two", "three", "four"] {
        println!("{:?}", total(name));
    }
}
