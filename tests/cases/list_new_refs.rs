//! A list of `&T` made empty by name and pushed copies of, as clap's `Command::unroll_arg_requires`,
//! and one of `&String`, as its `did_you_mean` takes.

#[derive(Clone, PartialEq)]
struct Id(String);

fn unroll(start: &Id, all: &[(Id, Id)]) -> Vec<Id> {
    let mut processed = Vec::new();
    let mut todo = vec![start];
    let mut out = Vec::new();
    while let Some(a) = todo.pop() {
        if processed.contains(&a) {
            continue;
        }
        processed.push(a);
        for (from, to) in all {
            if from == a {
                todo.push(to);
                out.push(to.clone());
            }
        }
    }
    out
}

fn longest(values: Vec<&String>) -> usize {
    values.iter().map(|v| v.len()).max().unwrap_or(0)
}

pub fn run() -> String {
    let a = Id("a".to_string());
    let all = vec![(a.clone(), Id("b".to_string())), (Id("b".to_string()), Id("c".to_string())), (Id("c".to_string()), a.clone())];
    let names = vec!["ab".to_string(), "abcd".to_string()];
    let got = unroll(&a, &all).iter().map(|i| i.0.clone()).collect::<Vec<_>>().join(",");
    format!("{got} {}", longest(names.iter().collect()))
}
