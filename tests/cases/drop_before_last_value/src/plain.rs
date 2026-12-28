use crate::open;
use std::cell::Cell;

pub fn answered(closed: &Cell<u32>, said: &str) -> Result<u8, String> {
    let door = open("a", closed);
    let text = format!("{said}{}", door.size);
    Ok(if text.starts_with("ok") && !text.is_empty() { 0 } else { 1 })
}

pub const LEAST: u32 = 3;

pub fn least(closed: &Cell<u32>, n: u32) -> u32 {
    let door = open("least", closed);
    if n > door.size { n } else { LEAST }
}

pub fn early(closed: &Cell<u32>, n: u32) -> Result<(u32, bool), String> {
    let _outer = open("outer", closed);
    if n == 0 {
        return Err("nothing".to_owned());
    }
    let door = open("inner", closed);
    let size = door.size + n;
    if n == 1 {
        return Ok((size, false));
    }
    Ok((size, size > 8))
}

pub fn told(closed: &Cell<u32>, n: u32) -> String {
    let mut text = String::new();
    let door = open("told", closed);
    for _ in 0..n {
        text.push_str(door.name);
    }
    text
}

pub fn refused(closed: &Cell<u32>, n: u32) -> anyhow::Result<u32> {
    let door = open("refused", closed);
    if n < door.size {
        anyhow::bail!("too few");
    }
    Ok(n)
}
