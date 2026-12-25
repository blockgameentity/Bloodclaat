// An `eyre::Report` made, wrapped and asked about.
use eyre::{Report, Result, WrapErr, eyre};
use std::fmt;

#[derive(Debug)]
struct Missing(u32);

impl fmt::Display for Missing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "missing {}", self.0)
    }
}

impl std::error::Error for Missing {}

fn find(n: u32) -> Result<u32> {
    if n == 0 {
        return Err(eyre!("nothing asked for"));
    }
    if n == 1 {
        return Err(Report::msg("one is not looked up"));
    }
    if n == 2 {
        return Err(Report::new(Missing(n)));
    }
    if n == 3 {
        let failed: std::result::Result<(), Missing> = Err(Missing(n));
        failed?;
    }
    Ok(n * 10)
}

fn load(n: u32) -> Result<u32> {
    find(n).wrap_err_with(|| format!("loading {n}")).wrap_err("starting")
}

fn main() {
    for n in 0..5 {
        match load(n) {
            Ok(v) => println!("{v}"),
            Err(e) => {
                println!("{e} | {e:#}");
                for cause in e.chain() {
                    println!("- {cause}");
                }
                println!("root {}", e.root_cause());
                match e.downcast_ref::<Missing>() {
                    Some(m) => println!("was {}", m.0),
                    None => println!("not Missing"),
                }
            }
        }
    }
}
