//! A generic map extended from an iterator held as a value, whose pairs say its key and value, as
//! clap's `FlatMap::extend_unchecked` in `Conflicts::with_args`.

#[derive(Clone, PartialEq)]
struct Id(String);

struct FlatMap<K, V> {
    keys: Vec<K>,
    values: Vec<V>,
}

impl<K: PartialEq, V> FlatMap<K, V> {
    fn extend_unchecked(&mut self, iter: impl IntoIterator<Item = (K, V)>) {
        for (key, value) in iter {
            self.keys.push(key);
            self.values.push(value);
        }
    }
}

struct Arg {
    id: Id,
    present: bool,
}

struct Matcher {
    args: Vec<Arg>,
}

impl Matcher {
    fn args(&self) -> impl Iterator<Item = &Arg> {
        self.args.iter()
    }
}

pub fn run() -> String {
    let m = Matcher {
        args: vec![Arg { id: Id("a".to_string()), present: true }, Arg { id: Id("b".to_string()), present: false }, Arg { id: Id("c".to_string()), present: true }],
    };
    let mut potential = FlatMap { keys: Vec::new(), values: Vec::new() };
    potential.extend_unchecked(m.args().filter(|a| a.present).map(|a| (a.id.clone(), vec![a.id.clone()])));
    potential.keys.iter().zip(potential.values.iter()).map(|(k, v)| format!("{}{}", k.0, v.len())).collect::<Vec<_>>().join(" ")
}
