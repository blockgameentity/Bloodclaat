//! A place written again after a `let else` lent it.
struct Line {
    items: Vec<u32>,
}

struct Reader {
    line: Option<Line>,
}

impl Reader {
    fn plain(&mut self) -> Option<u32> {
        let Some(line) = self.line.as_mut() else {
            return None;
        };
        match line.items.pop() {
            Some(item) => Some(item),
            None => {
                self.line = None;
                None
            }
        }
    }

    fn lent(&mut self) -> Option<u32> {
        let Some(line) = &mut self.line else {
            return None;
        };
        if let Some(item) = line.items.pop() {
            return Some(item);
        }
        self.line = None;
        None
    }

    fn straight(&mut self) -> u32 {
        let Some(line) = self.line.as_mut() else {
            return 0;
        };
        line.items.push(7);
        let n = line.items.len() as u32;
        self.line = None;
        n
    }
}

fn main() {
    let mut r = Reader { line: Some(Line { items: vec![1] }) };
    println!("{:?} {:?} {}", r.plain(), r.plain(), r.line.is_none());
    r.line = Some(Line { items: vec![1] });
    println!("{:?} {:?} {}", r.lent(), r.lent(), r.line.is_none());
    r.line = Some(Line { items: vec![1] });
    println!("{} {}", r.straight(), r.line.is_none());
}
