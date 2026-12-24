static LOG: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

fn note(what: &str, x: u32) -> u32 {
    LOG.lock().unwrap().push_str(&format!("{what}{x} "));
    x
}

fn add_to(list: &mut Vec<u32>) -> u32 {
    list.push(note("add", 9));
    list.len() as u32
}

fn next_id() -> u32 {
    note("id", 3)
}

fn listed(first: u32, rest: impl Iterator<Item = u32>) -> String {
    format!("{first}: {:?}", rest.collect::<Vec<_>>())
}

pub fn run() -> String {
    let mut list = vec![1u32, 2];
    let mut out = listed(add_to(&mut list), list.iter().map(|&x| note("m", x)));
    out += &listed(next_id(), (0..next_id()).map(|x| note("r", x)));
    // The names that the counts are given stand in literals too.
    let mut it = (1u32..6).map(|x| x * 2).enumerate().take_while(|&(i, _)| i < 2).map(|(i, x)| format!("count_6 taken_8 done_3 {i} {x} break"));
    let mut next = || it.next();
    out += &format!("\n{:?} {:?} {:?} {:?}\n", next(), next(), next(), next());
    let odd = |x: u32| if x % 2 == 1 { Some(x * 10) } else { None };
    let flat: Vec<u32> = list.iter().map(|&x| odd(x)).flatten().collect();
    let held: Vec<Option<u32>> = vec![Some(4), None, Some(5)];
    let kept: Vec<u32> = held.iter().copied().filter(|o| o.is_some()).flatten().collect();
    out += &format!("{flat:?} {kept:?}\n");
    out += &LOG.lock().unwrap();
    out
}
