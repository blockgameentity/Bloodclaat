// Two parameters `impl Trait` of one bound, given types that are one in Blood: each reaches the impl of its own type.
trait Part {
    fn kind(&self) -> &'static str;
    fn text(self) -> String;
    fn number(self) -> Result<u32, Self>
    where
        Self: Sized,
    {
        Err(self)
    }
}
impl Part for &'static str {
    fn kind(&self) -> &'static str {
        "lent"
    }
    fn text(self) -> String {
        format!("&{self}")
    }
}
impl Part for String {
    fn kind(&self) -> &'static str {
        "own"
    }
    fn text(self) -> String {
        self
    }
}
impl Part for u32 {
    fn kind(&self) -> &'static str {
        "number"
    }
    fn text(self) -> String {
        self.to_string()
    }
    fn number(self) -> Result<u32, Self> {
        Ok(self)
    }
}

struct Headers(Vec<String>);
impl Headers {
    fn append(&mut self, key: impl Part, value: impl Part) -> bool {
        let kinds = format!("{}/{}", key.kind(), value.kind());
        let show = |s: &str| format!("{kinds} {s}");
        self.0.push(show(&format!("{}={}", key.text(), value.text())));
        self.0.len() > 1
    }
}
fn pair<T: Part>(first: impl Part, middle: T, last: impl Part) -> String {
    let name = match first.number() {
        Ok(n) => format!("#{n}"),
        Err(first) => first.text(),
    };
    format!("{name} {} {}", middle.text(), last.kind())
}

fn main() {
    let mut h = Headers(Vec::new());
    println!("{}", h.append("a", String::from("b")));
    println!("{}", h.append(String::from("c"), "d"));
    h.append("e", "f");
    h.append(String::from("g"), String::from("h"));
    h.append(7, "i");
    h.append("j", 8);
    for line in &h.0 {
        println!("{line}");
    }
    println!("{}", pair("a", String::from("b"), String::from("c")));
    println!("{}", pair(String::from("a"), "b", "c"));
    println!("{}", pair(3, "b", String::from("c")));
    println!("{}", pair("a", 4, 5));
}
