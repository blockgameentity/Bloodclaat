//! What a method lends, pushed into a list of `&T`, as clap's `Command::unroll_args_in_group`.

#[derive(Clone, PartialEq)]
struct Id(String);

struct Arg {
    id: Id,
    requires: Vec<Id>,
}

impl Arg {
    fn get_id(&self) -> &Id {
        &self.id
    }
}

fn with_requires(args: &[Arg]) -> Vec<String> {
    let mut found = Vec::new();
    let mut names = Vec::new();
    for a in args {
        if !a.requires.is_empty() {
            found.push(a.get_id());
        }
        for r in &a.requires {
            if !found.contains(&r) {
                found.push(r);
            }
        }
    }
    for i in found {
        names.push(i.0.clone());
    }
    names
}

pub fn run() -> String {
    let args = vec![
        Arg { id: Id("a".to_string()), requires: vec![Id("b".to_string())] },
        Arg { id: Id("c".to_string()), requires: vec![] },
        Arg { id: Id("d".to_string()), requires: vec![Id("b".to_string()), Id("e".to_string())] },
    ];
    with_requires(&args).join(",")
}
