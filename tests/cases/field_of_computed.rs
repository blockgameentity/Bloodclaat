//! A borrow of a field of what is computed: of a reference `?` gives, and of a temporary.
struct Ssh {
    host: String,
    port: u16,
}

struct Config {
    ssh: Option<Ssh>,
    pair: (String, u32),
}

fn make(n: u32) -> Ssh {
    Ssh { host: format!("made{n}"), port: n as u16 }
}

fn hosts(cfg: &Config) -> Result<String, String> {
    let host = &cfg.ssh.as_ref().ok_or("no builder")?.host;
    let port = &cfg.ssh.as_ref().ok_or("no port")?.port;
    let built = &make(7).host;
    let second = &cfg.ssh.as_ref().ok_or_else(|| "none".to_string())?.host;
    Ok(format!("{host} {port} {built} {second} {}", cfg.pair.0))
}

pub fn run() -> String {
    let with = Config {
        ssh: Some(Ssh { host: "h".into(), port: 22 }),
        pair: ("p".into(), 1),
    };
    let without = Config { ssh: None, pair: ("q".into(), 2) };
    format!("{:?} {:?}", hosts(&with), hosts(&without))
}
