use std::cmp::Ordering;

#[derive(PartialEq)]
struct Level(u8);
struct Filter(Option<u8>);

impl PartialEq<Filter> for Level {
    fn eq(&self, other: &Filter) -> bool {
        other.0 == Some(self.0)
    }
}

impl PartialOrd<Filter> for Level {
    fn partial_cmp(&self, other: &Filter) -> Option<Ordering> {
        Some(rank(&other.0).cmp(&(self.0 as usize)))
    }
    fn lt(&self, other: &Filter) -> bool {
        rank(&other.0) < (self.0 as usize)
    }
    fn le(&self, other: &Filter) -> bool {
        rank(&other.0) <= (self.0 as usize)
    }
    fn gt(&self, other: &Filter) -> bool {
        rank(&other.0) > (self.0 as usize)
    }
}

fn rank(x: &Option<u8>) -> usize {
    match x {
        Some(n) => *n as usize,
        None => 9,
    }
}

pub fn run() -> String {
    let mut out = String::new();
    for l in 0..4u8 {
        for f in [Filter(None), Filter(Some(2))] {
            let l = Level(l);
            out.push_str(&format!("{} {} {} {}\n", l < f, l <= f, l > f, l >= f));
        }
    }
    out
}
