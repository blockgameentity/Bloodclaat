// A method that answers the next step of an iterator it holds, as clap's IdsRef.
#[derive(Clone, Debug)]
struct Id(String);

struct Ids<'a> {
    iter: std::slice::Iter<'a, Id>,
}

impl<'a> Iterator for Ids<'a> {
    type Item = &'a Id;

    fn next(&mut self) -> Option<&'a Id> {
        self.iter.next()
    }
}

impl<'a> DoubleEndedIterator for Ids<'a> {
    fn next_back(&mut self) -> Option<&'a Id> {
        self.iter.next_back()
    }
}

fn main() {
    let held = vec![Id("a".to_string()), Id("b".to_string()), Id("c".to_string())];
    let mut ids = Ids { iter: held.iter() };
    println!("{:?}", ids.next());
    println!("{:?}", ids.next_back().map(|i| i.0.len()));
    for id in ids {
        println!("{}", id.0);
    }
    println!("{}", held.len());
}
