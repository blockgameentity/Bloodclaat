//! A method of a generic struct answering `impl Iterator`, walked, filtered and chained.

#[derive(Debug, Clone, PartialEq)]
struct Id(String);

struct Child<T> {
    id: T,
    weight: u32,
}

struct Graph<T>(Vec<Child<T>>);

impl<T: PartialEq + Clone> Graph<T> {
    fn iter(&self) -> impl Iterator<Item = &T> {
        self.0.iter().map(|r| &r.id)
    }

    fn weights(&self) -> u32 {
        self.0.iter().map(|r| r.weight).sum()
    }
}

fn unrolled(required: &Graph<Id>, incls: &[Id]) -> Vec<Id> {
    let mut all = Vec::new();
    for a in required.iter() {
        all.push(a.clone());
    }
    for a in required.iter().chain(incls.iter()) {
        all.push(a.clone());
    }
    all
}

fn main() {
    let graph = Graph(vec![
        Child { id: Id("one".to_string()), weight: 1 },
        Child { id: Id("two".to_string()), weight: 2 },
    ]);
    let incls = [Id("three".to_string())];
    println!("{:?}", unrolled(&graph, &incls));
    let long: Vec<&Id> = graph.iter().filter(|id| id.0.len() > 2).collect();
    println!("{} {}", long.len(), graph.weights());
    println!("{}", graph.iter().any(|id| *id == incls[0]));
}
