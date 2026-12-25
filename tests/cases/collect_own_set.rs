struct Set<T> {
    all: Vec<T>,
}

impl<T: PartialEq> FromIterator<T> for Set<T> {
    fn from_iter<I: IntoIterator<Item = T>>(items: I) -> Self {
        let mut all = Vec::new();
        for item in items {
            if !all.contains(&item) {
                all.push(item);
            }
        }
        Set { all }
    }
}

impl<T> IntoIterator for Set<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;
    fn into_iter(self) -> Self::IntoIter {
        self.all.into_iter()
    }
}

struct Arg {
    heading: Option<&'static str>,
}

impl Arg {
    fn heading(&self) -> Option<&str> {
        self.heading
    }
}

pub fn run() -> String {
    let args = vec![
        Arg { heading: Some("one") },
        Arg { heading: None },
        Arg { heading: Some("two") },
        Arg { heading: Some("one") },
    ];
    let set = args.iter().filter_map(|a| a.heading()).collect::<Set<_>>();
    let mut out = String::new();
    for heading in set {
        out.push_str(heading);
        out.push(';');
    }
    out
}
