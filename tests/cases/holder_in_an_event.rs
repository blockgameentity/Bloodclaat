//! A struct that holds two `&mut`, put in an event that a visitor is given by value and that takes
//! it apart, as an archive library's `FileContents` in `Event::Regular`: what the visitor left unread and
//! the reader's place are seen by the maker.
struct Source {
    data: Vec<u8>,
    at: usize,
}

impl Source {
    fn next(&mut self) -> Option<u8> {
        let byte = self.data.get(self.at).copied()?;
        self.at += 1;
        Some(byte)
    }
}

struct Contents<'a> {
    size: u64,
    remaining: &'a mut u64,
    source: &'a mut Source,
}

impl Contents<'_> {
    fn copy_to(&mut self, out: &mut Vec<u8>, most: u64) -> Result<u64, String> {
        let mut copied = 0;
        while *self.remaining > 0 && copied < most {
            let byte = self.source.next().ok_or("the end")?;
            *self.remaining -= 1;
            copied += 1;
            out.push(byte);
        }
        Ok(copied)
    }
}

enum Event<'a, C = &'a [u8]> {
    Start { name: Option<&'a [u8]> },
    Regular { name: Option<&'a [u8]>, contents: C },
}

/// What a visitor writes out, from either kind of event.
trait Payload {
    fn write_to(self, out: &mut Vec<u8>) -> Result<(), String>;
}

impl Payload for &[u8] {
    fn write_to(self, out: &mut Vec<u8>) -> Result<(), String> {
        out.extend_from_slice(self);
        Ok(())
    }
}

impl Payload for Contents<'_> {
    fn write_to(mut self, out: &mut Vec<u8>) -> Result<(), String> {
        let most = if self.size > 4 { 4 } else { self.size };
        self.copy_to(out, most).map(drop)
    }
}

struct Visitor {
    out: Vec<u8>,
    seen: u32,
}

impl Visitor {
    fn name(&mut self, name: Option<&[u8]>) {
        match name {
            Some(name) => self.out.extend_from_slice(name),
            None => self.out.push(b'?'),
        }
    }

    fn visit<C: Payload>(&mut self, event: Event<'_, C>) -> Result<(), String> {
        self.seen += 1;
        match event {
            Event::Start { name } => self.name(name),
            Event::Regular { name, contents } => {
                self.name(name);
                contents.write_to(&mut self.out)?;
            }
        }
        Ok(())
    }
}

struct Cursor<'a> {
    source: &'a mut Source,
}

impl Cursor<'_> {
    fn token<T>(
        &mut self,
        size: u64,
        with: impl FnOnce(u64, &mut u64, &mut Source) -> Result<T, String>,
    ) -> Result<T, String> {
        let mut remaining = size;
        let answer = with(size, &mut remaining, self.source)?;
        println!("left {remaining}");
        while remaining > 0 {
            self.source.next().ok_or("cut")?;
            remaining -= 1;
        }
        Ok(answer)
    }
}

fn decode(
    source: &mut Source,
    mut visitor: impl FnMut(Event<'_, Contents<'_>>) -> Result<(), String>,
) -> Result<(), String> {
    let mut cursor = Cursor { source };
    node(&mut cursor, 0, &mut visitor)
}

fn node(
    cursor: &mut Cursor<'_>,
    depth: u32,
    visitor: &mut impl FnMut(Event<'_, Contents<'_>>) -> Result<(), String>,
) -> Result<(), String> {
    visitor(Event::Start { name: None })?;
    let size = cursor.source.next().ok_or("no size")? as u64;
    let name = [b'a' + depth as u8];
    cursor.token(size, |size, remaining, source| {
        visitor(Event::Regular { name: Some(&name), contents: Contents { size, remaining, source } })
    })?;
    if depth < 2 {
        node(cursor, depth + 1, visitor)?;
    }
    Ok(())
}

fn run(data: &[u8]) {
    let mut source = Source { data: data.to_vec(), at: 0 };
    let mut visitor = Visitor { out: Vec::new(), seen: 0 };
    let answer = decode(&mut source, |event| visitor.visit(event));
    println!("{answer:?} {} {} {:?}", source.at, visitor.seen, String::from_utf8_lossy(&visitor.out));
}

fn main() {
    run(b"\x02xy\x06abcdef\x01zrest");
    run(b"\x02xy\x06abc");
    run(b"");
    let mut visitor = Visitor { out: Vec::new(), seen: 0 };
    println!("{:?}", visitor.visit(Event::Regular { name: None, contents: &b"plain"[..] }));
    println!("{} {:?}", visitor.seen, String::from_utf8_lossy(&visitor.out));
}
