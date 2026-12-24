use anyhow::{Context, Result};

fn port(s: &str) -> Result<u16> {
    Ok(s.parse()?)
}

fn main() -> Result<()> {
    println!("{}", port("80")?);
    port("http").context("reading the port").context("starting")?;
    println!("not reached");
    Ok(())
}
