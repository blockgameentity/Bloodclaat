// A struct over a `&mut` to any decoder, `dyn` ones too, whose methods call the decoder.
use std::collections::HashMap;

struct Tags<'lt, R: Decode + ?Sized> {
    decoder: &'lt mut R,
    entries: &'lt HashMap<u16, Entry>,
}

#[derive(Clone, Debug)]
struct Entry {
    at: usize,
    len: usize,
}

trait Decode {
    fn value(&mut self, entry: &Entry) -> Result<Vec<u8>, String>;
    fn fill(&mut self, entry: &Entry, buf: &mut Vec<u8>) -> Result<(), String>;
}

struct Bytes {
    data: Vec<u8>,
    asked: usize,
}

impl Decode for Bytes {
    fn value(&mut self, entry: &Entry) -> Result<Vec<u8>, String> {
        self.asked += 1;
        self.data.get(entry.at..entry.at + entry.len).map(|v| v.to_vec()).ok_or_else(|| "past the end".to_string())
    }

    fn fill(&mut self, entry: &Entry, buf: &mut Vec<u8>) -> Result<(), String> {
        buf.clear();
        buf.extend(self.value(entry)?);
        Ok(())
    }
}

impl<'a, R: Decode + ?Sized> Tags<'a, R> {
    fn find(&mut self, tag: u16) -> Result<Option<Vec<u8>>, String> {
        let entry = match self.entries.get(&tag) {
            None => return Ok(None),
            Some(entry) => entry.clone(),
        };
        self.decoder.value(&entry).map(Some)
    }

    fn find_into(&mut self, tag: u16, buf: &mut Vec<u8>) -> Result<Option<Entry>, String> {
        let entry = match self.entries.get(&tag) {
            None => return Ok(None),
            Some(entry) => entry.clone(),
        };
        self.decoder.fill(&entry, buf)?;
        Ok(Some(entry))
    }
}

struct Image {
    entries: HashMap<u16, Entry>,
}

impl Image {
    fn sum(&self, decoder: &mut dyn Decode) -> Result<u32, String> {
        let mut tags = Tags { decoder, entries: &self.entries };
        let found = tags.find(1)?.unwrap_or_default();
        Ok(found.iter().map(|b| *b as u32).sum())
    }
}

fn main() {
    let mut entries = HashMap::new();
    entries.insert(1, Entry { at: 1, len: 2 });
    entries.insert(2, Entry { at: 3, len: 9 });
    let mut b = Bytes { data: vec![1, 2, 3, 4], asked: 0 };
    let image = Image { entries };
    println!("{:?}", image.sum(&mut b));
    let mut tags = Tags { decoder: &mut b, entries: &image.entries };
    let mut buf = vec![0; 7];
    println!("{:?} {buf:?}", tags.find_into(1, &mut buf));
    println!("{:?} {:?}", tags.find(2), tags.find(3));
    println!("{}", b.asked);
}
