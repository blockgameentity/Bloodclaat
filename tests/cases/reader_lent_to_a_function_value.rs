//! A reader that keeps its bytes, handed as a `&mut dyn` to a function value it calls for every member: structs, lists and maps,
//! as the XML codec of the AWS SDK.
use std::sync::Arc;

#[derive(Debug)]
enum Bad {
    Ended,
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
    let mut kept = Kept { bytes: vec![1, 2, 3, 4, 5], seen: vec![], settings };
    println!("{:?}", read(&mut kept));
    println!("left {} saw {:?}", kept.bytes.len(), kept.seen);
}
