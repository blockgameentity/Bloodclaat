// An iterator of the program's own given to a method that keeps it, whose answer names its type: chrono's
// `DelayedFormat<StrftimeItems>`.
use std::borrow::Borrow;
use std::fmt;

#[derive(Clone, Debug)]
enum Item<'a> {
    Literal(&'a str),
    Hour,
    Minute,
}

#[derive(Clone, Debug)]
struct Items<'a> {
    rest: &'a str,
}

impl<'a> Items<'a> {
    fn new(s: &'a str) -> Items<'a> {
        Items { rest: s }
    }
}

impl<'a> Iterator for Items<'a> {
    type Item = Item<'a>;
    fn next(&mut self) -> Option<Item<'a>> {
        if self.rest.is_empty() {
            return None;
        }
        if let Some(after) = self.rest.strip_prefix('%') {
            let item = if after.starts_with('H') { Item::Hour } else { Item::Minute };
            self.rest = &after[1..];
            return Some(item);
        }
        let n = self.rest.find('%').unwrap_or(self.rest.len());
        let (text, rest) = self.rest.split_at(n);
        self.rest = rest;
        Some(Item::Literal(text))
    }
}

struct Delayed<I> {
    time: Time,
    items: I,
}

impl<'a, I: Iterator<Item = B> + Clone, B: Borrow<Item<'a>>> Delayed<I> {
    fn new(time: Time, items: I) -> Delayed<I> {
        Delayed { time, items }
    }
}

impl<'a, I: Iterator<Item = B> + Clone, B: Borrow<Item<'a>>> fmt::Display for Delayed<I> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for item in self.items.clone() {
            match item.borrow() {
                Item::Literal(s) => f.write_str(s)?,
                Item::Hour => write!(f, "{:02}", self.time.0)?,
                Item::Minute => write!(f, "{:02}", self.time.1)?,
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
struct Time(u32, u32);

impl Time {
    fn format_with_items<'a, I, B>(&self, items: I) -> Delayed<I>
    where
        I: Iterator<Item = B> + Clone,
        B: Borrow<Item<'a>>,
    {
        Delayed::new(*self, items)
    }

    fn format<'a>(&self, fmt: &'a str) -> Delayed<Items<'a>> {
        self.format_with_items(Items::new(fmt))
    }
}

fn main() {
    let t = Time(7, 45);
    println!("{}", t.format("%H:%M"));
    println!("{} {}", t.format("at %H"), t.format(""));
}
