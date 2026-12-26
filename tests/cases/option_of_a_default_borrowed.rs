// `as_ref` of what `unwrap_or` picks between a field and a default borrowed where it is written.
#[derive(Clone, Debug)]
struct Filter {
    name: String,
}

#[derive(Clone, Default)]
struct Config {
    pre: Option<Option<Filter>>,
}

impl Config {
    fn filter(&self) -> Option<&Filter> {
        self.pre.as_ref().unwrap_or(&None).as_ref()
    }
}

fn main() {
    let none = Config::default();
    let empty = Config { pre: Some(None) };
    let some = Config { pre: Some(Some(Filter { name: "a".to_string() })) };
    for c in [&none, &empty, &some] {
        println!("{:?} {}", c.filter(), c.filter().map_or(0, |f| f.name.len()));
    }
}
