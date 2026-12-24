const MARK: [u8; 2] = [3, 4];

struct Finder<'n> {
    needle: &'n [u8],
}

impl<'n> Finder<'n> {
    fn new<B: ?Sized + AsRef<[u8]>>(needle: &'n B) -> Finder<'n> {
        Finder { needle: needle.as_ref() }
    }

    fn find(&self, hay: &[u8]) -> Option<usize> {
        hay.windows(self.needle.len()).position(|w| w == self.needle)
    }
}

fn find<B: ?Sized + AsRef<[u8]>>(hay: &[u8], needle: &B) -> Option<usize> {
    Finder::new(needle).find(hay)
}

pub fn run() -> String {
    let hay = [1u8, 2, 3, 4, 5];
    format!("{:?} {:?} {}", find(&hay, &MARK), find(&hay, &[9u8, 9, 9]), lent())
}

fn pairs(xs: &Vec<u8>) -> impl Iterator<Item = &[u8]> {
    xs.chunks(2)
}

pub fn lent() -> usize {
    let file = vec![1u8, 2, 3];
    let n = pairs(&file).last().map(|p| p.len()).unwrap_or(0);
    n + file.len()
}
