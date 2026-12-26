//! What a search is given is lent to it, whatever it is given as, and stays the caller's: a text's
//! bytes are neither copied nor kept, so ten thousand searches take no more memory than one.
struct Input<'h> {
    haystack: &'h [u8],
    start: usize,
}

impl<'h> Input<'h> {
    fn new<H: ?Sized + AsRef<[u8]>>(haystack: &'h H) -> Input<'h> {
        let haystack = haystack.as_ref();
        Input { haystack, start: haystack.len() / 2 }
    }
}

struct Searcher {
    byte: u8,
}

impl Searcher {
    fn search(&self, input: &Input) -> Option<usize> {
        input.haystack[input.start..].iter().position(|&b| b == self.byte).map(|i| i + input.start)
    }

    fn find(&self, text: &str) -> Option<usize> {
        self.search(&Input::new(text))
    }
}

/// The most memory the process has had, in kilobytes.
fn peak() -> usize {
    let status = std::fs::read_to_string("/proc/self/status").unwrap();
    let line = status.lines().find(|l| l.starts_with("VmHWM:")).unwrap();
    line.split_whitespace().nth(1).unwrap().parse().unwrap()
}

fn main() {
    let s = Searcher { byte: b'!' };
    let mut found = 0;
    let mut early = 0;
    for i in 0..10_000usize {
        let mut text = "0123456789abcdef".repeat(6400);
        text.push_str(if i % 3 == 0 { "!" } else { "?" });
        found += s.find(&text).map_or(0, |at| at % 1000);
        if i == 100 {
            early = peak();
        }
    }
    println!("{found}");
    println!("flat: {}", peak() < early + 20_000);
    let owned = String::from("ab!");
    let bytes = vec![b'x', b'!', b'y', b'!'];
    println!("{:?} {:?}", s.search(&Input::new(&owned)), s.search(&Input::new("short!")));
    println!("{:?} {:?}", s.search(&Input::new(&bytes)), s.search(&Input::new(&bytes[1..2])));
    println!("{:?} {:?}", s.search(&Input::new("")), s.find("h\u{e9}!"));
}
