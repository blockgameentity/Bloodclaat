// An impl for a list of any plain value beside those for lists of one kind of value: only the bounds
// of the parameter tell them apart, as with zeroize's [Z] and [MaybeUninit<Z>].
pub trait Plain: Copy + Default {}

impl Plain for u8 {}
impl Plain for u32 {}

pub trait Clear {
    fn clear(&mut self);
    fn left(&self) -> usize;
}

impl<Z: Plain> Clear for [Z] {
    fn clear(&mut self) {
        for z in self.iter_mut() {
            *z = Z::default();
        }
    }
    fn left(&self) -> usize {
        self.len()
    }
}

impl<Z> Clear for [Option<Z>] {
    fn clear(&mut self) {
        for z in self.iter_mut() {
            *z = None;
        }
    }
    fn left(&self) -> usize {
        self.iter().filter(|z| z.is_some()).count()
    }
}

struct Held {
    bytes: Vec<u8>,
    words: [u32; 2],
    names: Vec<Option<String>>,
}

impl Held {
    fn clear(&mut self) {
        self.bytes[1..].clear();
        self.words.as_mut_slice().clear();
        self.names[..2].clear();
    }
}

pub fn run() -> String {
    let mut held = Held {
        bytes: vec![1, 2, 3],
        words: [4, 5],
        names: vec![Some("a".to_string()), None, Some("b".to_string())],
    };
    let before = held.names.as_slice().left();
    held.clear();
    format!("{:?} {:?} {:?} {before} {} {}", held.bytes, held.words, held.names, held.names[..].left(), held.bytes.as_slice().left())
}
