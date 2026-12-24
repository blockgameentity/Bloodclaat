#[derive(Clone, Debug)]
struct Value(String);

struct Matched {
    vals: Vec<Vec<Value>>,
}

impl Matched {
    fn flat(&self) -> std::iter::Flatten<std::slice::Iter<'_, Vec<Value>>> {
        self.vals.iter().flatten()
    }

    fn into_flat(self) -> std::iter::Flatten<std::vec::IntoIter<Vec<Value>>> {
        self.vals.into_iter().flatten()
    }
}

fn main() {
    let m = Matched { vals: vec![vec![Value("a".to_string())], vec![Value("b".to_string()), Value("c".to_string())]] };
    for v in m.flat() {
        println!("{v:?}");
    }
    let first = m.flat().next();
    println!("{first:?} {}", m.vals.len());
    for v in m.into_flat() {
        println!("{}", v.0);
    }
}
