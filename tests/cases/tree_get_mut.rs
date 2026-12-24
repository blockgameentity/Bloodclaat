use std::collections::BTreeMap;

struct Page {
    used: u32,
    marks: Vec<u32>,
}

fn touch(map: &mut BTreeMap<u32, Page>, key: u32) -> Option<u32> {
    let p = map.get_mut(&key)?;
    p.used += 1;
    Some(p.used)
}

fn head(map: &mut BTreeMap<u32, Page>, key: u32) {
    let p = map.get_mut(&key).expect("present");
    p.marks.push(key);
}

fn mark(map: &mut BTreeMap<u32, Page>, key: u32) -> bool {
    let Some(p) = map.get_mut(&key) else { return false };
    p.marks.push(p.used);
    true
}


fn main() {
    let mut pages = BTreeMap::new();
    pages.insert(1, Page { used: 0, marks: Vec::new() });
    println!("{:?} {:?}", touch(&mut pages, 1), touch(&mut pages, 2));
    head(&mut pages, 1);
    println!("{} {}", mark(&mut pages, 1), mark(&mut pages, 3));
    println!("{} {:?}", pages[&1].used, pages[&1].marks);
    println!("{}", pages.len());
}
