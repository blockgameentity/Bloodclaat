use std::collections::BTreeMap;
use std::process::Command;
use std::sync::Mutex;

struct Boot {
    device: String,
}

struct Node {
    ssh: String,
    boot: Option<Boot>,
}

fn start(node: &Node) -> Result<String, &'static str> {
    let tb = node.boot.as_ref().ok_or("no boot")?;
    Ok(tb.device.clone())
}

fn host(node: &Node) -> &str {
    node.ssh.rsplit_once('@').map_or(node.ssh.as_str(), |(_, h)| h)
}

fn mounted(path: &std::path::Path) -> bool {
    let p = path.to_string_lossy();
    std::fs::read_to_string("/proc/mounts").is_ok_and(|m| m.lines().any(|l| l.split_whitespace().nth(1) == Some(p.as_ref())))
}

fn usage(text: &str) -> Option<(u64, u64)> {
    let nums: Vec<u64> = text.lines().nth(1).unwrap_or("").split_whitespace().filter_map(|n| n.parse().ok()).collect();
    match nums[..] {
        [size, used] => Some((size, used)),
        _ => None,
    }
}

struct Board(Mutex<BTreeMap<String, u32>>);

impl Board {
    fn json(&self) -> Vec<String> {
        let board = self.0.lock().unwrap();
        let all: BTreeMap<&String, u32> = board.iter().map(|(name, age)| (name, *age + 1)).collect();
        all.iter().map(|(n, a)| format!("{n}={a}")).collect()
    }
}

fn run(cmd: &mut Command) -> bool {
    cmd.status().is_ok_and(|s| s.success())
}

fn switch(system: &str) -> bool {
    run(Command::new("test").args(["-n", system]))
}

fn main() {
    let node = Node { ssh: "me@box".to_string(), boot: Some(Boot { device: "/dev/x".into() }) };
    let bare = Node { ssh: "box2".to_string(), boot: None };
    println!("{:?} {:?}", start(&node), start(&bare));
    println!("{} {}", host(&node), host(&bare));
    println!("{} {}", mounted(std::path::Path::new("/proc")), mounted(std::path::Path::new("/nowhere")));
    println!("{:?} {:?}", usage("a b\n 10 4\n"), usage("x"));
    let board = Board(Mutex::new(BTreeMap::from([("b".to_string(), 1), ("a".to_string(), 2)])));
    println!("{:?}", board.json());
    println!("{} {}", switch("x"), switch(""));
}
