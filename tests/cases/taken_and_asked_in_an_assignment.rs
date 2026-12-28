//! `starter = self.pending.take()?` into a local that has its type already, as icu_normalizer's `Composition::next`,
//! and the same as an argument and in a struct.
#[derive(Debug, Clone, PartialEq)]
struct Pending {
    character: char,
    value: u32,
}

struct Steps {
    pending: Option<Pending>,
    more: Vec<Pending>,
}

impl Steps {
    fn next(&mut self) -> Option<char> {
        let mut starter = Pending { character: '\0', value: 0 };
        for _ in 0..2 {
            starter = self.pending.take()?;
            self.pending = self.more.pop();
            if starter.value > 1 {
                break;
            }
        }
        Some(starter.character)
    }

    fn shown(&mut self) -> Option<String> {
        let text = show(self.pending.take()?);
        Some(text)
    }

    fn swapped(&mut self) -> Option<(Pending, u32)> {
        let other = Pending { character: 'x', value: 9 };
        Some((self.pending.replace(other)?, 1))
    }
}

fn show(p: Pending) -> String {
    format!("{}={}", p.character, p.value)
}

fn main() {
    let of = |character, value| Pending { character, value };
    let mut steps = Steps { pending: Some(of('a', 1)), more: vec![of('d', 1), of('c', 5), of('b', 3)] };
    println!("{:?} {:?}", steps.next(), steps.pending);
    println!("{:?} {:?}", steps.swapped(), steps.pending);
    println!("{:?} {:?}", steps.shown(), steps.pending);
    println!("{:?} {:?}", steps.swapped(), steps.pending);
    println!("{:?} {:?}", steps.next(), steps.more);
    println!("{:?} {:?}", steps.next(), steps.shown());
}
