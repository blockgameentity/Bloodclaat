//! `Ok(self.out)` of a `&mut` that a field holds: the answer would be a copy, and what is written through it lost.
//@ gap: end: a `&mut` kept as a value, which would be a copy
trait End {
    type Ok;
    fn end(self) -> Result<Self::Ok, String>;
}

struct Pairs<'a> {
    out: &'a mut Vec<u32>,
}

impl<'a> End for Pairs<'a> {
    type Ok = &'a mut Vec<u32>;
    fn end(self) -> Result<Self::Ok, String> {
        Ok(self.out)
    }
}

fn filled() -> Vec<u32> {
    let mut list = vec![1];
    let pairs = Pairs { out: &mut list };
    pairs.end().unwrap().push(2);
    list
}

pub fn run() -> String {
    let asked = std::env::args().count() > 100;
    if asked {
        format!("{:?}", filled())
    } else {
        "not asked".to_string()
    }
}
