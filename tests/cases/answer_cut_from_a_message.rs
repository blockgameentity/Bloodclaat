//! A trait's method that takes a message over borrowed bytes by value and answers with a part of it, also through a `dyn`.
struct Held<'a>(&'a mut [u8]);

impl<'a> Held<'a> {
    fn into_inner(self) -> &'a mut [u8] {
        self.0
    }

    fn len(&self) -> usize {
        self.0.len()
    }
}

struct Opaque<'a> {
    kind: u8,
    payload: Held<'a>,
}

#[derive(Debug)]
struct Plain<'a> {
    kind: u8,
    payload: &'a [u8],
}

impl<'a> Opaque<'a> {
    fn into_plain(self, from: usize) -> Plain<'a> {
        let Self { kind, payload } = self;
        Plain { kind, payload: &payload.into_inner()[from..] }
    }
}

trait Decrypter: Send {
    fn decrypt<'a>(&mut self, msg: Opaque<'a>, seq: u64) -> Result<Plain<'a>, String>;
}

struct Xor {
    key: u8,
    done: u64,
}

struct Short;

impl Decrypter for Xor {
    fn decrypt<'a>(&mut self, msg: Opaque<'a>, seq: u64) -> Result<Plain<'a>, String> {
        if msg.payload.len() < 2 {
            return Err(format!("message {seq} is too short"));
        }
        for b in msg.payload.0.iter_mut() {
            *b ^= self.key;
        }
        self.done += seq;
        Ok(msg.into_plain(1))
    }
}

impl Decrypter for Short {
    fn decrypt<'a>(&mut self, _msg: Opaque<'a>, seq: u64) -> Result<Plain<'a>, String> {
        Err(format!("no key for {seq}"))
    }
}

fn open(with: &mut dyn Decrypter, bytes: &mut [u8], seq: u64) -> String {
    match with.decrypt(Opaque { kind: 23, payload: Held(bytes) }, seq) {
        Ok(plain) => format!("{} {:?}", plain.kind, plain.payload),
        Err(e) => e,
    }
}

fn main() {
    let mut xor = Xor { key: 1, done: 0 };
    let mut bytes = [2, 3, 4];
    println!("{}", open(&mut xor, &mut bytes, 5));
    println!("{bytes:?} {}", xor.done);
    println!("{}", open(&mut xor, &mut bytes[..1], 6));
    println!("{}", open(&mut Short, &mut bytes, 7));
}
