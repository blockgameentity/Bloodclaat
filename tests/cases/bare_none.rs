struct Held(Vec<u8>);

impl Held {
    fn take(&self, n: usize) -> Option<Vec<u8>> {
        self.0.get(..n).map(|s| s.to_vec())
    }
}

pub fn run() -> String {
    let h = Held(vec![1, 2, 3]);
    assert_eq!(h.take(9), None);
    assert_eq!(h.take(2).as_deref(), Some(&[1u8, 2][..]));
    assert_eq!(h.take(9).as_deref(), None);
    "done".to_string()
}
