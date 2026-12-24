// Two generic types that hold each other, taken apart by patterns, mapped to another argument and
// moved out of, at a struct of the program as the argument.

#[derive(Clone, Debug)]
struct Name {
    text: String,
}

#[derive(Clone, Debug)]
struct Branch<T> {
    label: T,
    limbs: Vec<Limb<T>>,
}

#[derive(Clone, Debug)]
enum Limb<T> {
    End { value: T, size: u32 },
    Fork(Box<Branch<T>>),
}

struct Forest {
    all: Vec<Branch<Name>>,
}

fn total<T>(branch: &Branch<T>) -> u32 {
    let mut sum = 0;
    for limb in &branch.limbs {
        sum += match limb {
            Limb::End { size, .. } => *size,
            Limb::Fork(inner) => total(inner),
        };
    }
    sum
}

impl<T> Branch<T> {
    fn new(label: T) -> Branch<T> {
        Branch { label, limbs: Vec::new() }
    }

    fn take(&mut self) -> Option<Limb<T>> {
        self.limbs.pop()
    }

    fn map<U>(&self, f: fn(&T) -> U) -> Branch<U> {
        let mut to = Branch::new(f(&self.label));
        for limb in &self.limbs {
            to.limbs.push(match limb {
                Limb::End { value, size } => Limb::End { value: f(value), size: *size },
                Limb::Fork(inner) => Limb::Fork(Box::new(inner.map(f))),
            });
        }
        to
    }
}

fn length(name: &Name) -> usize {
    name.text.len()
}

fn main() {
    let name = |text: &str| Name { text: text.to_string() };
    let mut inner = Branch::new(name("in"));
    inner.limbs.push(Limb::End { value: name("leaf"), size: 2 });
    let mut outer = Branch::new(name("out"));
    outer.limbs.push(Limb::Fork(Box::new(inner)));
    outer.limbs.push(Limb::End { value: name("tip"), size: 5 });
    let mut forest = Forest { all: vec![outer.clone()] };
    println!("{}", total(&forest.all[0]));
    println!("{:?}", forest.all[0].map(length));
    if let Some(Limb::End { value, size }) = forest.all[0].take() {
        println!("{value:?} {size}");
    }
    println!("{} {}", total(&forest.all[0]), total(&outer));
    println!("{:?}", outer.label);
}
