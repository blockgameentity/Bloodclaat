// The item with the greatest or least key, lent by a function that is generic over the items.
#[derive(Clone, Debug)]
pub struct Entry {
    name: String,
    size: u32,
}

fn largest<'a, T>(list: &'a [T], of: fn(&T) -> u32) -> Option<&'a T> { list.iter().max_by_key(|x| of(x)) }

fn least<'a, T, K: Ord>(list: &'a [T], of: impl Fn(&T) -> K) -> Option<&'a T> { list.iter().min_by_key(|x| of(x)) }

fn named<'a>(list: &'a [Entry]) -> Option<&'a Entry> { list.iter().min_by_key(|x| &x.name) }

fn end<'a, T>(list: &'a [T]) -> Option<&'a T> { list.iter().last() }

fn last_where<'a, T>(list: &'a [T], of: fn(&T) -> bool) -> Option<&'a T> { list.iter().filter(|x| of(x)).last() }

fn third<'a>(list: &'a [Entry]) -> Option<&'a Entry> { list.iter().nth(2) }

fn by_size<'a>(list: &'a [Entry]) -> [Option<&'a Entry>; 2] {
    [list.iter().filter(|x| x.size < 9).max_by(|a, b| a.size.cmp(&b.size)), list.iter().min_by(|a, b| b.size.cmp(&a.size))]
}

fn entry(name: &str, size: u32) -> Entry { Entry { name: name.to_string(), size } }

pub fn run() -> String {
    let list = vec![entry("d", 3), entry("b", 9), entry("a", 3), entry("c", 9)];
    let none: Vec<Entry> = vec![];
    let sizes = [4u8, 9, 9, 1];
    let last = sizes.iter().enumerate().max_by_key(|(_, x)| **x).map(|(i, _)| i);
    let first = sizes.iter().enumerate().min_by_key(|(_, x)| u8::MAX - **x).map(|(i, _)| i);
    let owned = list.clone().into_iter().max_by_key(|x| (x.size, x.name.clone())).map(|x| x.name);
    let kept = [end(&list), last_where(&list, |x| x.size < 9 && x.name != "a"), third(&list), by_size(&list)[0], by_size(&list)[1]];
    let kept: Vec<_> = kept.iter().map(|x| x.map(|x| x.name.as_str())).collect();
    format!(
        "{:?} {:?} {:?} {:?} {:?} {:?} {last:?} {first:?} {owned:?}",
        kept,
        largest(&list, |x| x.size).map(|x| x.name.as_str()),
        least(&list, |x| x.size).map(|x| x.name.as_str()),
        least(&list, |x| x.name.clone()).map(|x| x.size),
        named(&list).map(|x| x.size),
        largest(&none, |x| x.size).is_none(),
    )
}
