//! An enum whose variant holds an `Option`, taken out by a `match` on `&mut` and put back, as
//! icu_locale_core's `ShortBoxSlice` iterator does: what stands there meanwhile is `None`.
enum Short {
    ZeroOne(Option<String>),
    Two(Vec<String>),
}

struct Slice(Short);

impl Slice {
    fn push(&mut self, item: String) {
        self.0 = match std::mem::replace(&mut self.0, Short::ZeroOne(None)) {
            Short::ZeroOne(None) => Short::ZeroOne(Some(item)),
            Short::ZeroOne(Some(prev)) => Short::Two(vec![prev, item]),
            Short::Two(mut v) => {
                v.push(item);
                Short::Two(v)
            }
        };
    }

    fn next(&mut self) -> Option<String> {
        match &mut self.0 {
            Short::ZeroOne(option) => option.take(),
            Short::Two(v) => v.pop(),
        }
    }

    fn show(&self) -> String {
        match &self.0 {
            Short::ZeroOne(None) => "none".to_string(),
            Short::ZeroOne(Some(one)) => one.clone(),
            Short::Two(v) => v.join(","),
        }
    }
}

pub fn run() -> String {
    let mut s = Slice(Short::ZeroOne(None));
    let mut out = s.show();
    for word in ["a", "b", "c"] {
        s.push(word.to_string());
        out += &format!(" {}", s.show());
    }
    while let Some(word) = s.next() {
        out += &format!("\n{word}");
    }
    let mut one = Slice(Short::ZeroOne(Some("seven".to_string())));
    out += &format!("\n{:?} {:?}", one.next(), one.next());
    out
}
