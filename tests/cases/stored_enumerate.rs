struct Slots { entries: std::iter::Enumerate<std::vec::IntoIter<Option<u32>>>, left: usize }

impl Iterator for Slots {
    type Item = (usize, u32);
    fn next(&mut self) -> Option<(usize, u32)> {
        for (key, entry) in &mut self.entries {
            if let Some(v) = entry {
                self.left -= 1;
                return Some((key, v));
            }
        }
        None
    }
}

pub fn run() -> String {
    let v = vec![None, Some(5), None, Some(7)];
    let s = Slots { entries: v.into_iter().enumerate(), left: 2 };
    let mut out = String::new();
    for (k, v) in s { out += &format!("{k}={v} "); }
    out
}
