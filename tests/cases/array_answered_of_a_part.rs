// Functions and a method that answer `&[T; N]` made of a part of a list with try_into().unwrap().
struct Words<'a> {
    of: &'a [String],
}

impl Words<'_> {
    fn pair(&self, index: usize) -> &[String; 2] {
        let start = 2 * index;
        let slice = &self.of[start..(start + 2)];
        slice.try_into().unwrap()
    }
}

fn head(of: &[u8]) -> &[u8; 4] {
    of[..4].try_into().expect("four")
}

fn sum(of: &[u8; 4]) -> u32 {
    of.iter().map(|b| *b as u32).sum()
}

fn main() {
    let bytes: Vec<u8> = (1..=12).collect();
    println!("{:?} {}", head(&bytes), sum(head(&bytes[5..])));
    let own: Vec<String> = ["a", "b", "c", "d"].iter().map(|s| s.to_string()).collect();
    let words = Words { of: &own };
    let [a, b] = words.pair(1);
    println!("{a}{b} {:?}", words.pair(0));
}
