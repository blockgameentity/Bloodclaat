//! `?` where a local of the program that ends with it is called `e`, as in h2's `Decoder::decode_literal`.
struct Entry {
    name: &'static str,
}

impl Drop for Entry {
    fn drop(&mut self) {
        println!("drop {}", self.name);
    }
}

fn read(ok: bool) -> Result<u32, Entry> {
    if ok { Ok(4) } else { Err(Entry { name: "error" }) }
}

fn made(ok: bool) -> Result<(Entry, u32), Entry> {
    let e = Entry { name: "entry" };
    let v = 1;
    let value = read(ok)?;
    Ok((e, value + v))
}

fn maybe(ok: bool) -> Option<Entry> {
    let e = Entry { name: "maybe" };
    let value = read(ok).ok()?;
    println!("{value}");
    Some(e)
}

fn main() {
    for ok in [true, false] {
        match made(ok) {
            Ok((e, value)) => println!("{} {value}", e.name),
            Err(e) => println!("got {}", e.name),
        }
    }
    println!("{}", maybe(false).is_none());
    println!("{}", maybe(true).is_some());
}
