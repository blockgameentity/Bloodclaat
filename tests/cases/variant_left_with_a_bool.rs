// The payload of an enum's only variant changed in place, as clap's derived
// `update_from_arg_matches_mut` does: what stays behind meanwhile is the variant with nothing in it,
// its flag `false`.
#[derive(Debug)]
enum Cmd {
    Tier { config: String, dry_run: bool, limit: u32, tags: Vec<String> },
}

fn update(cmd: &mut Cmd, name: &str, more: &[&str]) -> usize {
    match cmd {
        Cmd::Tier { config, dry_run, limit, tags } if name == "tier" => {
            config.push_str(".new");
            *dry_run = !*dry_run;
            *limit += 1;
            for m in more {
                tags.push(m.to_string());
            }
            tags.len()
        }
        Cmd::Tier { tags, .. } => tags.len() + 100,
    }
}

struct Holder {
    cmd: Cmd,
}

impl Holder {
    fn update(&mut self, name: &str) -> usize {
        update(&mut self.cmd, name, &["held"])
    }
}

fn main() {
    let mut cmd = Cmd::Tier { config: "cloud".to_string(), dry_run: false, limit: 7, tags: vec!["a".to_string()] };
    println!("{}", update(&mut cmd, "tier", &["b", "c"]));
    println!("{:?}", cmd);
    println!("{}", update(&mut cmd, "other", &["d"]));
    println!("{}", update(&mut cmd, "tier", &[]));
    println!("{:?}", cmd);
    let mut h = Holder { cmd };
    println!("{} {}", h.update("tier"), h.update("no"));
    println!("{:?}", h.cmd);
}
