fn end(n: u64) -> Result<(), String> {
    if n > 5 { Err(format!("big {n}")) } else { Ok(()) }
}

fn get(n: u64) -> Result<String, String> {
    if n % 2 == 0 { Ok(n.to_string()) } else { Err(format!("odd {n}")) }
}

fn any(n: u64) -> Result<String, String> {
    let ret = get(n);
    match (ret, end(n)) {
        (Ok(ret), Ok(())) => Ok(ret),
        (Err(err), _) | (_, Err(err)) => Err(err),
    }
}

fn main() {
    for n in [2, 3, 6, 7] {
        println!("{:?}", any(n));
    }
}
