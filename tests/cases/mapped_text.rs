struct Row {
    key: String,
    value: String,
}

struct Settings {
    rows: Vec<Row>,
}

impl Settings {
    fn get(&self, key: &str) -> Option<&Row> {
        self.rows.iter().find(|r| r.key == key)
    }
    fn value(&self, key: &str) -> Option<&str> {
        self.get(key).map(|r| r.value.as_str())
    }
}

fn main() {
    let s = Settings { rows: vec![Row { key: "a".into(), value: "1".into() }] };
    println!("{:?} {:?}", s.value("a"), s.value("b"));
    println!("{}", s.value("a").map_or(0, str::len) + s.rows[0].value.len());
}
