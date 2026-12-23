fn pick(v: &[u32], i: usize) -> Result<u32, String> {
    let x = v.get(i).ok_or("missing")?;
    let why = "odd";
    Some(*x).filter(|n| n % 2 == 0).ok_or(why)?;
    Ok(*x)
}

pub fn run() -> String { format!("{:?} {:?} {:?}", pick(&[2, 3], 0), pick(&[2, 3], 1), pick(&[2, 3], 9)) }
