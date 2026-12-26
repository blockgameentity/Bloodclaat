// `to_owned` of a type of the program that is `Clone` is its clone, as for clap's `Str`.
#[derive(Clone)]
struct Name(String);

#[derive(Clone)]
struct Point {
    x: u32,
}

struct Arg {
    id: Name,
    names: Vec<Name>,
    at: Point,
}

impl Arg {
    fn id(&self) -> &Name {
        &self.id
    }

    fn at(&self) -> &Point {
        &self.at
    }

    fn render(&self, min: usize) -> String {
        let mut names = if self.names.is_empty() {
            vec![self.id().to_owned()]
        } else {
            self.names.clone()
        };
        let one = names.pop().unwrap();
        names = vec![one; min];
        let mut out = String::new();
        for n in &names {
            out.push_str(&n.0);
            out.push(' ');
        }
        out
    }
}

fn main() {
    let arg = Arg { id: Name("first".to_string()), names: Vec::new(), at: Point { x: 3 } };
    println!("{}", arg.render(2));
    let mut q = arg.at().to_owned();
    q.x += 1;
    println!("{} {}", arg.at.x, q.x);
    let held = &arg.at;
    let mut r = held.to_owned();
    r.x += 2;
    println!("{} {}", held.x, r.x);
}
