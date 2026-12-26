// An empty slice as one part of a tuple that a branch answers, and `Ok(())` as an arm where nothing else
// says the error, as regex-automata's sparse states and toml's `validate_struct_keys` have them.
fn cut(state: &[u8], is_match: bool) -> (&[u8], &[u8]) {
    let (ids, state) = if is_match {
        let n = state[0] as usize;
        (&state[1..][..n], &state[1..][n..])
    } else {
        (&[][..], state)
    };
    (ids, state)
}

#[derive(Debug, Clone)]
pub struct Fault {
    text: String,
    at: Option<usize>,
}

impl Fault {
    fn at(&self) -> Option<usize> {
        self.at
    }
    fn set_at(&mut self, at: Option<usize>) {
        self.at = at;
    }
}

pub enum Input {
    Table(Vec<u32>),
    Other,
}

fn all_even(values: &[u32]) -> Result<(), Fault> {
    match values.iter().find(|v| **v % 2 == 1) {
        Some(odd) => Err(Fault { text: format!("{odd} is odd"), at: None }),
        None => Ok(()),
    }
}

fn check(input: &Input, at: usize) -> Result<usize, Fault> {
    match input {
        Input::Table(values) => all_even(values),
        _ => Ok(()),
    }
    .map_err(|mut e| {
        if e.at().is_none() {
            e.set_at(Some(at));
        }
        e
    })?;
    Ok(at + 1)
}

fn main() {
    println!("{:?} {:?}", cut(&[2, 7, 8, 9], true), cut(&[2, 7, 8, 9], false));
    println!("{:?}", check(&Input::Table(vec![2, 4]), 1));
    println!("{:?}", check(&Input::Table(vec![2, 5]), 2));
    println!("{:?}", check(&Input::Other, 3));
}
