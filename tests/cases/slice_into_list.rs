// `.into()` of a slice makes a list or a boxed slice of its own.
struct Kept {
    shadow: Option<Box<[u8]>>,
    words: Vec<u32>,
}

fn keep(bytes: &[u8], words: &[u32]) -> Kept {
    Kept { shadow: Some(bytes.into()), words: words.into() }
}

pub fn run() -> String {
    let mut bytes = vec![1u8, 2, 3];
    let mut words = vec![4u32, 5, 6];
    let kept = keep(&bytes, &words[1..]);
    bytes[0] = 9;
    words[1] = 9;
    let names: Vec<String> = ["a", "b"].iter().map(|s| s.to_string()).collect();
    let owned: Box<[String]> = names[..].into();
    format!("{bytes:?} {words:?} {:?} {:?} {owned:?} {names:?}", kept.shadow, kept.words)
}
