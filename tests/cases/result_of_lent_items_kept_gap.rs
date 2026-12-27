//@ gap: an item with a lent slice, of an iterator of the program's own, kept in a list
// The items of an iterator of the program's own, each a `Result` of a struct that keeps a text of the input, put in a
// list where they are `Ok`: time's `parse_strftime_borrowed`.
#[derive(Debug, Clone, PartialEq)]
enum Item<'a> {
    Literal(&'a [u8]),
    Percent(u8),
}

#[derive(Debug, PartialEq)]
struct Bad(usize);

struct Tokens<'a> {
    input: &'a [u8],
    at: usize,
}

impl<'a> Tokens<'a> {
    fn new(input: &'a [u8]) -> Self {
        Tokens { input, at: 0 }
    }
}

impl<'a> Iterator for Tokens<'a> {
    type Item = Result<Item<'a>, Bad>;

    fn next(&mut self) -> Option<Self::Item> {
        let rest = &self.input[self.at..];
        if rest.is_empty() {
            return None;
        }
        if rest[0] == b'%' {
            let Some(&kind) = rest.get(1) else {
                return Some(Err(Bad(self.at)));
            };
            self.at += 2;
            return Some(Ok(Item::Percent(kind)));
        }
        let n = rest.iter().position(|&b| b == b'%').unwrap_or(rest.len());
        self.at += n;
        Some(Ok(Item::Literal(&rest[..n])))
    }
}

fn parse(s: &str) -> Result<Vec<Item<'_>>, Bad> {
    let mut items = Vec::with_capacity(4);
    for item in Tokens::new(s.as_bytes()) {
        items.push(match item {
            Ok(value) => value,
            Err(error) => {
                return Err(error);
            }
        });
    }
    Ok(items)
}

fn main() {
    println!("{:?}", parse("at %H:%M"));
    println!("{:?}", parse("%Yx%"));
    println!("{:?}", parse(""));
}
