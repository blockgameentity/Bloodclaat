// A list's items built into structs on the way to a function that takes any iterator of them, as
// regex's `Hir::alternation` hands its ranges to `ClassUnicode::new`.
#[derive(Debug, Clone, Copy)]
struct Range {
    start: char,
    end: char,
}

struct Class {
    ranges: Vec<Range>,
}

impl Class {
    fn new<I>(ranges: I) -> Class
    where
        I: IntoIterator<Item = Range>,
    {
        let mut class = Class { ranges: ranges.into_iter().collect() };
        class.ranges.sort_by_key(|r| r.start);
        class
    }
}

fn singletons(chars: Vec<char>) -> Class {
    let it = chars.into_iter().map(|ch| Range { start: ch, end: ch });
    Class::new(it)
}

fn main() {
    let class = singletons(vec!['z', 'a', 'm']);
    println!("{:?}", class.ranges);
}
