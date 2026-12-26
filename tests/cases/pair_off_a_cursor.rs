struct Walk<'de> {
    iter: std::slice::Iter<'de, (String, String)>,
    count: usize,
}

impl<'de> Walk<'de> {
    fn next_pair(&mut self) -> Option<(&'de String, &'de String)> {
        match self.iter.next() {
            Some((k, v)) => {
                self.count += 1;
                Some((k, v))
            }
            None => None,
        }
    }
}

fn main() {
    let all = vec![("a".to_string(), "1".to_string()), ("b".to_string(), "2".to_string())];
    let mut walk = Walk { iter: all.iter(), count: 0 };
    while let Some((k, v)) = walk.next_pair() {
        println!("{k}={v} {}", walk.count);
    }
}
