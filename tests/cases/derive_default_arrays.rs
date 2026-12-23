//! `Default` derived over fields Blood derives none for.
#[derive(Default)]
pub struct Flexible<T> {
    pub marker: (),
    pub rest: [T; 0],
}

#[derive(Default)]
pub struct Wide {
    pub bytes: [u8; 30],
    pub n: u32,
}

pub fn run() -> String {
    let f: Flexible<u32> = Default::default();
    let w = Wide::default();
    format!("{} {} {}", f.rest.len(), w.bytes[29], w.n)
}
