struct Matches {
    #[cfg(debug_assertions)]
    valid: Vec<u32>,
    args: std::collections::BTreeMap<u32, String>,
}

impl Matches {
    fn get(&self, id: u32) -> Option<String> {
        self.args.get(&id).cloned()
    }
}

fn main() {
    let mut m = Matches {
        #[cfg(debug_assertions)]
        valid: Vec::new(),
        args: Default::default(),
    };
    m.args.insert(1, "one".into());
    println!("{:?} {}", m.get(1), cfg!(debug_assertions));
}
