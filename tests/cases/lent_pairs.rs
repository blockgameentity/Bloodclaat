//! A pair found in a list of pairs: printed, and taken apart by a closure's pattern. And an array
//! of floats written where a slice is wanted.

fn total(of: &[f32]) -> f32 {
    of.iter().sum()
}

fn wide(of: &[f64]) -> f64 {
    of.iter().sum()
}

struct Sink {
    held: Vec<f32>,
}

impl Sink {
    fn take(&mut self, from: &[f32]) -> usize {
        self.held.extend_from_slice(from);
        self.held.len()
    }
}

pub fn run() -> String {
    let mut out = String::new();
    let names: Vec<(&str, usize)> = vec![("a", 1), ("bb", 2), ("ccc", 3)];
    let found: Option<&(&str, usize)> = names.iter().find(|(_, at)| *at == 2);
    out += &format!("{found:?}\n");
    out += &format!("{:?}\n", names.iter().find(|&&(n, _)| n == "zz"));
    out += &format!("{:?}\n", found.map(|(n, at)| n.len() + at));
    out += &format!("{:?}\n", names.first());
    out += &format!("{}\n", names.iter().position(|(_, at)| *at == 3).unwrap());

    let mut sink = Sink { held: Vec::new() };
    out += &format!("{}\n", sink.take(&[1.0; 8]));
    out += &format!("{}\n", sink.take(&[0.5, 0.25]));
    out += &format!("{} {}\n", total(&[2.0; 3]), total(&[1.5, 2.5]));
    out += &format!("{} {}\n", wide(&[0.1; 2]), total(&sink.held));
    out
}
