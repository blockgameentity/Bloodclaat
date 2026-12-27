//! A struct made over a reference to a value of a type parameter, which the function answers, as image's `crop_imm`.
//@ gap: a reference to a type parameter's value kept in what a function answers

trait View {
    fn wide(&self) -> usize;
}

struct Part<I> {
    of: I,
    from: usize,
}

impl<I> Part<I> {
    fn new(of: I, from: usize) -> Part<I> {
        Part { of, from }
    }
}

struct Row(Vec<u8>);

impl View for Row {
    fn wide(&self) -> usize {
        self.0.len()
    }
}

fn cut<V: View>(of: &V, from: usize) -> Part<&V> {
    let from = from.min(of.wide());
    Part::new(of, from)
}

fn main() {
    let row = Row(vec![1, 2, 3]);
    let part = cut(&row, 9);
    println!("{} {}", part.from, part.of.wide());
}
