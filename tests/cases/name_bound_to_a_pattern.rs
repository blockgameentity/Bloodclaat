fn only<'a>(words: &[&'a str]) -> Option<&'a str> {
    let mut iter = words.iter().copied();
    if let name @ Some(_) = iter.next() {
        if iter.next().is_none() {
            return name;
        }
    }
    None
}

fn kept(n: Option<u32>) -> u32 {
    if let whole @ Some(_) = n {
        return whole.unwrap() + 1;
    }
    0
}

fn main() {
    println!("{:?} {:?} {:?}", only(&["add"]), only(&["add", "list"]), only(&[]));
    println!("{} {}", kept(Some(4)), kept(None));
}
