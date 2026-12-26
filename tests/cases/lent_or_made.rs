//! A binding that is what a field already lends, or a value one branch makes and lends itself.

struct Graph {
    names: Vec<String>,
}

struct Usage<'a> {
    required: Option<&'a Graph>,
    base: &'a Graph,
}

impl<'a> Usage<'a> {
    fn made(&self) -> Graph {
        let mut names = self.base.names.clone();
        names.push("made".to_string());
        Graph { names }
    }

    fn count(&self) -> usize {
        let owned;
        let required = if let Some(required) = self.required {
            required
        } else {
            owned = self.made();
            &owned
        };
        required.names.len()
    }

    fn last(&self) -> String {
        let owned;
        let required = match self.required {
            Some(required) => required,
            None => {
                owned = self.made();
                &owned
            }
        };
        required.names[required.names.len() - 1].clone()
    }
}

fn main() {
    let base = Graph { names: vec!["a".to_string()] };
    let given = Graph { names: vec!["b".to_string(), "c".to_string(), "d".to_string()] };
    let with = Usage { required: Some(&given), base: &base };
    let without = Usage { required: None, base: &base };
    println!("{} {}", with.count(), without.count());
    println!("{} {}", with.last(), without.last());
}
