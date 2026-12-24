fn line(f: &[&str], out: &mut Vec<String>) -> Option<()> {
    match *f.first()? {
        "variant" => out.push((*f.get(1)?).to_owned()),
        _ => return None,
    }
    Some(())
}

fn main() {
    let mut out = Vec::new();
    println!("{:?} {:?}", line(&["variant", "v"], &mut out), line(&["no"], &mut out));
    println!("{:?} {out:?}", line(&["variant"], &mut out));
}
