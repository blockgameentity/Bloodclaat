//! `let x = match place.as_mut() { None => return .., Some(x) => x }`, a `&mut` that one arm gives and the other leaves without.
struct Line {
    items: Vec<u32>,
    taken: u32,
}

struct Reader {
    line: Option<Line>,
    last: Result<Line, String>,
}

impl Reader {
    fn next(&mut self) -> Option<u32> {
        let line = match self.line.as_mut() {
            None => return None,
            Some(line) => line,
        };
        line.taken += 1;
        match line.items.pop() {
            Some(item) => Some(item),
            None => {
                self.line = None;
                None
            }
        }
    }

    fn put(&mut self, item: u32) -> bool {
        let line = match &mut self.last {
            Ok(line) => line,
            Err(_) => return false,
        };
        line.items.push(item);
        line.taken += item;
        true
    }
}

fn largest(lists: &mut [Vec<u32>]) -> usize {
    let mut seen = 0;
    for list in lists {
        let first = match list.first_mut() {
            Some(first) => first,
            _ => continue,
        };
        *first += 10;
        seen += *first as usize;
    }
    seen
}

fn main() {
    let mut reader = Reader {
        line: Some(Line { items: vec![1, 2], taken: 0 }),
        last: Ok(Line { items: Vec::new(), taken: 0 }),
    };
    println!("{:?} {:?}", reader.next(), reader.line.as_ref().map(|l| l.taken));
    println!("{:?} {:?}", reader.next(), reader.line.as_ref().map(|l| l.taken));
    println!("{:?} {:?} {:?}", reader.next(), reader.line.is_none(), reader.next());
    println!("{} {}", reader.put(4), reader.put(5));
    if let Ok(line) = &reader.last {
        println!("{:?} {}", line.items, line.taken);
    }
    reader.last = Err("closed".to_string());
    println!("{}", reader.put(6));
    let mut lists = vec![vec![1, 2], Vec::new(), vec![3]];
    println!("{} {:?}", largest(&mut lists), lists);
}
