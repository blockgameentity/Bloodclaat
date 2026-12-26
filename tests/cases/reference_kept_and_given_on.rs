// A reference that a field, a local, a loop or an `Option` keeps, given to a `&T`: the type is what
// it leads to. The function changes a copy of its own, so its parameter has to own what it is given.
#[derive(Clone, Copy)]
pub struct Small {
    at: u32,
}

#[derive(Clone)]
pub struct Large {
    list: Vec<u32>,
}

pub trait Grow: Clone {
    fn grow(&mut self) -> u32;
    fn size(&self) -> u32;
}

impl Grow for Small {
    fn grow(&mut self) -> u32 {
        self.at += 1;
        self.at
    }
    fn size(&self) -> u32 { self.at }
}

impl Grow for Large {
    fn grow(&mut self) -> u32 {
        self.list.push(7);
        self.list.len() as u32
    }
    fn size(&self) -> u32 { self.list.len() as u32 }
}

fn grown<T: Grow>(from: &T) -> u32 {
    let mut own = from.clone();
    own.grow() * 10 + from.size()
}

fn pair<A: Grow, B: Grow>(a: &A, b: &B) -> u32 { grown(a) + grown(b) }

pub struct File<'a, T: Grow> {
    header: &'a T,
}

impl<'a, T: Grow> File<'a, T> {
    fn all(&self) -> u32 { grown(self.header) }
    fn with<U: Grow>(&self, other: &U) -> u32 { pair(self.header, other) }
}

pub struct Shelf<T> {
    one: T,
}

impl<T: Grow> Shelf<T> {
    fn beside(&self, other: &T) -> u32 { grown(&self.one) * 100 + grown(other) }
}

fn largest<'a, T: Grow>(list: &'a [T]) -> Option<&'a T> { if list[0].size() > list[1].size() { list.first() } else { list.last() } }

pub fn run() -> String {
    let small = Small { at: 4 };
    let large = Large { list: vec![1, 2] };
    let file = File { header: &small };
    let wide = File { header: &large };
    let kept = file.header;
    let mut sum = 0;
    for one in [&large, wide.header] {
        sum += grown(one);
    }
    let found = largest(&[Large { list: vec![] }, large.clone()]).map(|x| grown(x));
    let first = if let Some(x) = largest(&[small, Small { at: 9 }]) { grown(x) } else { 0 };
    let shelf = Shelf { one: small };
    format!(
        "{} {} {} {} {} {} {:?} {first} {} {} {}",
        grown(file.header), grown(wide.header), grown(kept), file.all(), wide.with(file.header), sum, found, shelf.beside(file.header), small.at, large.list.len()
    )
}
