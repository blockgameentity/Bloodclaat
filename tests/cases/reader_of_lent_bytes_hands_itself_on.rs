//! A reader that keeps a slice lent to it, and one that keeps its bytes, each handed as a `&mut dyn` to a function value it
//! calls for every member: lists, structs and maps, as the codecs of the AWS SDK.
use std::borrow::Cow;
use std::sync::Arc;

#[derive(Debug)]
enum Bad {
    Ended,
    Unknown { name: String },
}

struct Schema {
    name: &'static str,
    members: &'static [Schema],
}

trait Reader {
    fn structure(&mut self, schema: &Schema, each: &mut dyn FnMut(&Schema, &mut dyn Reader) -> Result<(), Bad>) -> Result<(), Bad>;
    fn list(&mut self, each: &mut dyn FnMut(&mut dyn Reader) -> Result<(), Bad>) -> Result<(), Bad>;
    fn map(&mut self, each: &mut dyn FnMut(String, &mut dyn Reader) -> Result<(), Bad>) -> Result<(), Bad>;
    fn number(&mut self) -> Result<u32, Bad>;
}

struct Settings {
    base: u32,
}

/// Reads `name:count …` from a slice of another's.
struct Lent<'a> {
    input: &'a [u8],
    position: usize,
    asked: u32,
    settings: Arc<Settings>,
}

impl<'a> Lent<'a> {
    fn next(&mut self) -> Result<u8, Bad> {
        let b = *self.input.get(self.position).ok_or(Bad::Ended)?;
        self.position += 1;
        Ok(b)
    }

    fn remaining(&self) -> &[u8] {
        &self.input[self.position..]
    }

    /// What stands before the next `:`, lent where nothing in it is escaped.
    fn word(&mut self) -> Result<Cow<'a, str>, Bad> {
        let start = self.position;
        let input = self.input;
        let rest = &input[start..];
        let mut i = 0;
        let mut escaped = false;
        while i < rest.len() && rest[i] != b':' {
            escaped |= rest[i] == b'\\';
            i += 1;
        }
        if i == rest.len() {
            return Err(Bad::Ended);
        }
        self.position = start + i + 1;
        let text = std::str::from_utf8(&input[start..start + i]).map_err(|_| Bad::Ended)?;
        Ok(if escaped { Cow::Owned(text.replace('\\', "")) } else { Cow::Borrowed(text) })
    }
}

impl<'a> Reader for Lent<'a> {
    fn structure(&mut self, schema: &Schema, each: &mut dyn FnMut(&Schema, &mut dyn Reader) -> Result<(), Bad>) -> Result<(), Bad> {
        loop {
            let left = self.remaining();
            if left.starts_with(b".") {
                self.position += 1;
                break;
            }
            let name = self.word()?;
            self.asked += 1;
            match schema.members.iter().find(|m| m.name == name.as_ref()) {
                Some(member) => each(member, self)?,
                None => return Err(Bad::Unknown { name: name.into_owned() }),
            }
        }
        Ok(())
    }

    fn list(&mut self, each: &mut dyn FnMut(&mut dyn Reader) -> Result<(), Bad>) -> Result<(), Bad> {
        let count = self.next()? - b'0';
        for _ in 0..count {
            each(self)?;
        }
        Ok(())
    }

    fn map(&mut self, each: &mut dyn FnMut(String, &mut dyn Reader) -> Result<(), Bad>) -> Result<(), Bad> {
        let count = self.next()? - b'0';
        for _ in 0..count {
            let key = self.word()?.into_owned();
            each(key, self)?;
        }
        Ok(())
    }

    fn number(&mut self) -> Result<u32, Bad> {
        Ok((self.next()? - b'0') as u32 * self.settings.base)
    }
}

/// Counts down, and keeps what it has.
struct Kept {
    bytes: Vec<u8>,
    seen: Vec<String>,
    settings: Arc<Settings>,
}

impl Reader for Kept {
    fn structure(&mut self, schema: &Schema, each: &mut dyn FnMut(&Schema, &mut dyn Reader) -> Result<(), Bad>) -> Result<(), Bad> {
        for member in schema.members {
            self.seen.push(member.name.to_string());
            each(member, self)?;
        }
        Ok(())
    }

    fn list(&mut self, each: &mut dyn FnMut(&mut dyn Reader) -> Result<(), Bad>) -> Result<(), Bad> {
        while self.bytes.len() > 2 {
            each(self)?;
        }
        Ok(())
    }

    fn map(&mut self, each: &mut dyn FnMut(String, &mut dyn Reader) -> Result<(), Bad>) -> Result<(), Bad> {
        while !self.bytes.is_empty() {
            let key = format!("k{}", self.bytes.len());
            each(key, self)?;
        }
        Ok(())
    }

    fn number(&mut self) -> Result<u32, Bad> {
        self.bytes.pop().map(|b| b as u32 * self.settings.base).ok_or(Bad::Ended)
    }
}

static MEMBERS: [Schema; 3] = [Schema { name: "l", members: &[] }, Schema { name: "m", members: &[] }, Schema { name: "n", members: &[] }];

fn read(from: &mut dyn Reader) -> Result<(Vec<u32>, Vec<(String, u32)>, u32), Bad> {
    let top = Schema { name: "top", members: &MEMBERS };
    let mut list = Vec::new();
    let mut map = Vec::new();
    let mut single = 0;
    from.structure(&top, &mut |member, reader| {
        match member.name {
            "l" => reader.list(&mut |r| {
                list.push(r.number()?);
                Ok(())
            })?,
            "m" => reader.map(&mut |key, r| {
                map.push((key, r.number()?));
                Ok(())
            })?,
            _ => single = reader.number().unwrap_or(77),
        }
        Ok(())
    })?;
    Ok((list, map, single))
}

fn main() {
    let settings = Arc::new(Settings { base: 2 });
    for text in [&b"l:3123m:2a:4b\\c:5n:9."[..], b"\\n:1l:0.", b"l:212x:", b"m:2a:1"] {
        let mut lent = Lent { input: text, position: 0, asked: 0, settings: settings.clone() };
        println!("{:?}", read(&mut lent));
        println!("at {} asked {}", lent.position, lent.asked);
    }
    let mut kept = Kept { bytes: vec![1, 2, 3, 4, 5], seen: vec![], settings };
    println!("{:?}", read(&mut kept));
    println!("left {} saw {:?}", kept.bytes.len(), kept.seen);
}
