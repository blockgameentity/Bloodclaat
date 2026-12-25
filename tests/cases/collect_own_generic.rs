// Collecting into a generic type of the program that has its own `FromIterator`.
#[derive(Clone, PartialEq, Debug)]
pub struct Id(String);

pub struct Set<T>(Vec<T>);

impl<T: PartialEq> FromIterator<T> for Set<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut all = Vec::new();
        for x in iter {
            if !all.contains(&x) {
                all.push(x);
            }
        }
        Set(all)
    }
}

impl<T> Set<T> {
    fn into_vec(self) -> Vec<T> {
        self.0
    }
}

pub struct Command {
    groups: Vec<(Id, Vec<Id>)>,
}

impl Command {
    fn group(&self, id: &Id) -> Option<&(Id, Vec<Id>)> {
        self.groups.iter().find(|g| g.0 == *id)
    }
    fn unroll(&self, id: &Id) -> Vec<Id> {
        self.group(id).map(|g| g.1.clone()).unwrap_or_default()
    }
}

pub struct Validator<'a> {
    cmd: &'a Command,
}

impl<'a> Validator<'a> {
    fn conflicts(&self, ids: &[Id]) -> Vec<String> {
        let ids = ids
            .iter()
            .flat_map(|c_id| {
                if self.cmd.group(c_id).is_some() {
                    self.cmd.unroll(c_id)
                } else {
                    vec![c_id.clone()]
                }
            })
            .collect::<Set<_>>()
            .into_vec();
        ids.iter().map(|c_id| c_id.0.to_uppercase()).collect()
    }
}

pub fn run() -> String {
    let id = |s: &str| Id(s.to_string());
    let cmd = Command { groups: vec![(id("g"), vec![id("a"), id("b")])] };
    let v = Validator { cmd: &cmd };
    format!("{:?}\n", v.conflicts(&[id("g"), id("b"), id("c")]))
}
