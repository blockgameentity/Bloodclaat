// Two types that hold each other and derive a partial order only: whether one's order is whole asks the other's.
#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub enum Term {
    Number(u32),
    Group(Box<Sum>),
}

#[derive(Debug, Clone, PartialEq, PartialOrd)]
pub struct Sum {
    pub first: Term,
    pub more: u8,
}

fn group(n: u32, more: u8) -> Term {
    Term::Group(Box::new(Sum { first: Term::Number(n), more }))
}

pub fn run() -> String {
    let deep = Term::Group(Box::new(Sum { first: group(4, 1), more: 0 }));
    format!(
        "{} {} {} {:?} {:?}",
        group(1, 2) < group(1, 3),
        group(2, 0) < group(1, 9),
        Term::Number(9) < group(0, 0),
        deep.partial_cmp(&group(4, 1)),
        deep.clone().partial_cmp(&deep),
    )
}
