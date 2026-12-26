// A struct generic over an iterator that its functions only walk, named with an iterator of the program.
use std::borrow::Borrow;
use std::fmt::{self, Display, Write};

#[derive(Clone, Debug, PartialEq)]
enum Item<'a> {
    Text(&'a str),
    Year,
    Day,
}

#[derive(Clone, Debug)]
struct Items<'a> {
    rest: &'a str,
}

impl<'a> Items<'a> {
    fn new(rest: &'a str) -> Items<'a> {
        Items { rest }
    }
}

impl<'a> Iterator for Items<'a> {
    type Item = Item<'a>;
    fn next(&mut self) -> Option<Item<'a>> {
        if self.rest.is_empty() {
            return None;
        }
        if let Some(after) = self.rest.strip_prefix("%Y") {
            self.rest = after;
            return Some(Item::Year);
        }
        if let Some(after) = self.rest.strip_prefix("%d") {
            self.rest = after;
            return Some(Item::Day);
        }
        let end = self.rest[1..].find('%').map_or(self.rest.len(), |n| n + 1);
        let (text, after) = self.rest.split_at(end);
        self.rest = after;
        Some(Item::Text(text))
    }
}

#[derive(Debug)]
struct Delayed<I> {
    date: Option<(i32, u8)>,
    items: I,
}

impl<'a, I: Iterator<Item = B> + Clone, B: Borrow<Item<'a>>> Delayed<I> {
    fn new(date: Option<(i32, u8)>, items: I) -> Delayed<I> {
        Delayed { date, items }
    }
    fn write_to(&self, w: &mut (impl Write + ?Sized)) -> fmt::Result {
        for item in self.items.clone() {
            match *item.borrow() {
                Item::Text(s) => w.write_str(s),
                Item::Year => self.number(w, true),
                Item::Day => self.number(w, false),
            }?;
        }
        Ok(())
    }
    fn number(&self, w: &mut (impl Write + ?Sized), year: bool) -> fmt::Result {
        match self.date {
            Some((y, _)) if year => write!(w, "{y:04}"),
            Some((_, d)) => write!(w, "{d:02}"),
            None => Err(fmt::Error),
        }
    }
}

impl<'a, I: Iterator<Item = B> + Clone, B: Borrow<Item<'a>>> Display for Delayed<I> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut result = String::new();
        self.write_to(&mut result)?;
        f.pad(&result)
    }
}

struct Date(i32, u8);

impl Date {
    fn format_with_items<'a, I, B>(&self, items: I) -> Delayed<I>
    where
        I: Iterator<Item = B> + Clone,
        B: Borrow<Item<'a>>,
    {
        Delayed::new(Some((self.0, self.1)), items)
    }
    fn format<'a>(&self, text: &'a str) -> Delayed<Items<'a>> {
        self.format_with_items(Items::new(text))
    }
}

fn main() {
    let day = Date(2026, 7);
    println!("{}", day.format("%Y-%d"));
    let shown = day.format("day %d of %Y").to_string();
    println!("{shown} {}", shown.len());
    println!("{:>12}|", day.format("%d.%Y"));
}
