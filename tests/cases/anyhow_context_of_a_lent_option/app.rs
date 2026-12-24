use anyhow::{Context, Result};

struct Boot {
    device: String,
}

struct Config {
    boot: Option<Boot>,
}

fn start(cfg: &Config) -> Result<String> {
    let tb = cfg.boot.as_ref().context("no trusted boot")?;
    Ok(tb.device.clone())
}

fn main() {
    println!("{:?}", start(&Config { boot: Some(Boot { device: "/dev/x".into() }) }).ok());
    println!("{}", start(&Config { boot: None }).err().map(|e| e.to_string()).unwrap_or_default());
}
