struct Matches {
    #[cfg(debug_assertions)]
    valid: Vec<u32>,
    args: std::collections::BTreeMap<u32, String>,
    first: u32,
    second: u32,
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
        first: 10,
        second: 20,
    };
    m.args.insert(1, "one".into());
    println!("{:?} {} {} {}", m.get(1), m.first, m.second, cfg!(debug_assertions));
}
