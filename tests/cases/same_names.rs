//! Impls whose functions would share one name in Blood.
#[derive(Clone, Copy)]
pub struct Angle(u16);

impl From<Angle> for u16 {
    fn from(a: Angle) -> u16 {
        a.0
    }
}

impl From<Angle> for u32 {
    fn from(a: Angle) -> u32 {
        u32::from(a.0) * 1000
    }
}

pub struct Key {
    len: u64,
}

impl From<&str> for Key {
    fn from(s: &str) -> Key {
        let _ = s;
        Key { len: 1 }
    }
}

impl From<&String> for Key {
    fn from(s: &String) -> Key {
        let _ = s;
        Key { len: 2 }
    }
}

impl From<String> for Key {
    fn from(s: String) -> Key {
        let _ = s;
        Key { len: 3 }
    }
}

pub fn run() -> String {
    let owned = String::from("three");
    let a = Key::from("ab");
    let b = Key::from(&owned);
    let c: Key = owned.into();
    format!("{} {} {}\n", a.len, b.len, c.len)
}
