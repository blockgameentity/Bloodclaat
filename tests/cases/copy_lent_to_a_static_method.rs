// `&mut x.clone()` handed to a function of a trait or a type: the copy has no name of its own.
#[derive(Clone, Debug, PartialEq)]
pub struct Matches {
    pub left: Vec<String>,
}

pub trait FromMatches: Sized {
    fn from_matches_mut(m: &mut Matches) -> Result<Self, String>;
    fn from_matches(m: &Matches) -> Result<Self, String> {
        Self::from_matches_mut(&mut m.clone())
    }
    fn update_mut(&mut self, m: &mut Matches) -> Result<(), String>;
    fn update(&mut self, m: &Matches) -> Result<(), String> {
        self.update_mut(&mut m.clone())
    }
}

#[derive(Debug)]
pub struct Args {
    pub name: String,
}

impl FromMatches for Args {
    fn from_matches_mut(m: &mut Matches) -> Result<Self, String> {
        let name = m.left.pop().ok_or("nothing left")?;
        Ok(Args { name })
    }
    fn update_mut(&mut self, m: &mut Matches) -> Result<(), String> {
        self.name = m.left.pop().ok_or_else(|| "nothing left".to_string())?;
        Ok(())
    }
}

pub struct Nested {
    pub inner: Args,
}

impl FromMatches for Nested {
    fn from_matches_mut(m: &mut Matches) -> Result<Self, String> {
        Ok(Nested { inner: <Args as FromMatches>::from_matches_mut(m)? })
    }
    fn from_matches(m: &Matches) -> Result<Self, String> {
        Self::from_matches_mut(&mut m.clone())
    }
    fn update_mut(&mut self, m: &mut Matches) -> Result<(), String> {
        self.inner.update_mut(m)
    }
    fn update(&mut self, m: &Matches) -> Result<(), String> {
        self.update_mut(&mut m.clone())
    }
}

fn parsed<T: FromMatches>(m: &Matches) -> Result<T, String> {
    T::from_matches(m)
}

fn taken(times: usize, m: &mut Matches) -> usize {
    for _ in 0..times {
        m.left.pop();
    }
    m.left.len()
}

fn after(m: &Matches) -> usize {
    taken(2, &mut m.clone())
}

pub fn run() -> String {
    let m = Matches { left: vec!["a".into(), "b".into(), "c".into()] };
    let mut n: Nested = parsed(&m).unwrap();
    let first = n.inner.name.clone();
    let shorter = Matches { left: vec!["z".into()] };
    n.update(&shorter).unwrap();
    let mut args: Args = parsed(&shorter).unwrap();
    args.update(&m).unwrap();
    let none = n.update(&Matches { left: vec![] });
    format!("{first} {} {} {:?} {} {} {}", n.inner.name, args.name, none, after(&m), m.left.len(), shorter.left.len())
}
