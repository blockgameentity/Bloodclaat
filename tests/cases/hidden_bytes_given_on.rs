//! What a function answers as `impl AsRef<[u8]>`, given on to one that takes such a value, as aws-sigv4's signing key.
mod key {
    pub struct Tag {
        bytes: [u8; 4],
    }

    impl AsRef<[u8]> for Tag {
        fn as_ref(&self) -> &[u8] {
            &self.bytes
        }
    }

    pub fn list(secret: &str, day: u8) -> impl AsRef<[u8]> {
        let mut out = secret.as_bytes().to_vec();
        out.push(day);
        out
    }

    pub fn array(day: u8) -> impl AsRef<[u8]> {
        [day, day + 1, day + 2]
    }

    pub fn own(day: u8) -> impl AsRef<[u8]> {
        Tag { bytes: [day; 4] }
    }

    pub fn text(day: u8) -> impl AsRef<str> {
        format!("day {day}")
    }

    /// What another one answers.
    pub fn passed(day: u8) -> impl AsRef<[u8]> {
        list("ab", day)
    }
}

fn sign(key: impl AsRef<[u8]>, text: &[u8]) -> u32 {
    let mut sum = 0u32;
    for b in key.as_ref() {
        sum = sum.wrapping_mul(31).wrapping_add(*b as u32);
    }
    text.iter().fold(sum, |s, b| s ^ *b as u32)
}

fn length(text: impl AsRef<str>) -> usize {
    text.as_ref().len()
}

pub fn run() -> String {
    let kept = key::list("AWS4", 7);
    let first = kept.as_ref().len();
    let by_list = sign(kept, b"text");
    let by_ref = sign(&key::passed(3), b"more");
    format!(
        "{first} {by_list} {by_ref} {} {} {} {}",
        sign(key::array(9), b"x"),
        sign(key::own(2), b"y"),
        length(key::text(12)),
        key::text(1).as_ref()
    )
}
