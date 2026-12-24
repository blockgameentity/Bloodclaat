// Fields and signatures written as an associated type of a type of the program, through an alias
// too, as toml's wrappers of `toml_edit`'s serializers and `Map`'s `IntoIter`.

trait Open {
    type Sequence;
    fn open(&self) -> Self::Sequence;
}

struct Plain {
    start: u64,
}

struct Counter {
    at: u64,
}

impl Open for Plain {
    type Sequence = Counter;
    fn open(&self) -> Counter {
        Counter { at: self.start }
    }
}

type Inner = <Plain as Open>::Sequence;

struct Wrapper {
    inner: Inner,
}

struct Items(Vec<String>);

struct Each {
    left: Vec<String>,
}

impl Iterator for Each {
    type Item = String;
    fn next(&mut self) -> Option<String> {
        self.left.pop()
    }
}

impl IntoIterator for Items {
    type Item = String;
    type IntoIter = Each;
    fn into_iter(self) -> Each {
        Each { left: self.0 }
    }
}

struct Walk {
    iter: <Items as IntoIterator>::IntoIter,
}

fn bump(mut counter: <Plain as Open>::Sequence) -> Inner {
    counter.at += 1;
    counter
}

fn main() {
    let plain = Plain { start: 4 };
    let mut wrapper = Wrapper { inner: plain.open() };
    wrapper.inner = bump(wrapper.inner);
    println!("{}", wrapper.inner.at);
    let mut walk = Walk { iter: Items(vec!["a".to_string(), "b".to_string()]).into_iter() };
    while let Some(word) = walk.iter.next() {
        println!("{word}");
    }
}
