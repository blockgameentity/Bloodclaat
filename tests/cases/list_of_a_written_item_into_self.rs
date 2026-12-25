// A list of an item that `&mut self` lends to be written, walked while another list of `self` is
// written, as clap's _build_self fills its groups from each argument.
#[derive(Clone)]
struct Arg {
    name: String,
    groups: Vec<String>,
    built: u32,
}

struct Group {
    id: String,
    args: Vec<String>,
}

struct Command {
    args: Vec<Arg>,
    groups: Vec<Group>,
}

impl Command {
    fn build(&mut self) {
        for a in self.args.iter_mut() {
            for g in &a.groups {
                if let Some(ag) = self.groups.iter_mut().find(|grp| grp.id == *g) {
                    ag.args.push(a.name.clone());
                } else {
                    let mut ag = Group { id: g.clone(), args: Vec::new() };
                    ag.args.push(a.name.clone());
                    self.groups.push(ag);
                }
            }
            a.built += 1;
        }
    }
}

fn arg(name: &str, groups: &[&str]) -> Arg {
    Arg { name: name.to_string(), groups: groups.iter().map(|g| g.to_string()).collect(), built: 0 }
}

fn main() {
    let mut c = Command { args: vec![arg("a", &["x", "y"]), arg("b", &["y"])], groups: Vec::new() };
    c.build();
    for g in &c.groups {
        println!("{} {:?}", g.id, g.args);
    }
    for a in &c.args {
        println!("{} {}", a.name, a.built);
    }
}
