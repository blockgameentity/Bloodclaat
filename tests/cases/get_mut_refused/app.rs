// `get_mut` whose missing element an adapter turns into the error `?` returns: of a list, a range of one
// and a map, with `ok_or`, `ok_or_else`, `context` and `with_context`.
use anyhow::{Context, Result};
use std::collections::HashMap;

struct Slot { used: bool, n: u32 }

#[derive(Debug)]
struct Missing(u32);

fn a(v: &mut Vec<Slot>, i: usize) -> Result<(), String> {
    let s = v.get_mut(i).ok_or("none")?;
    s.used = true;
    s.n += 1;
    Ok(())
}

fn b(v: &mut [u8], lo: usize) -> Option<()> {
    let part = v.get_mut(lo..lo + 2).ok_or(()).ok()?;
    part.copy_from_slice(&[7, 8]);
    v.get_mut(lo..lo + 1).ok_or("short").ok()?.copy_from_slice(&[9]);
    Some(())
}

fn c(m: &mut HashMap<u32, Slot>, k: u32) -> Result<u32, Missing> {
    let s = m.get_mut(&k).ok_or_else(|| {
        println!("no {k}");
        Missing(k)
    })?;
    s.n += 5;
    Ok(s.n)
}

fn d(v: &mut [u8], at: usize) -> Result<()> {
    v.get_mut(at..at + 2)
        .context("outside")?
        .copy_from_slice(&[1, 2]);
    let one = v.get_mut(at).with_context(|| format!("no byte {at}"))?;
    *one += 1;
    Ok(())
}

fn main() {
    let mut wide = [0u8; 3];
    println!("{:?} {wide:?}", d(&mut wide, 0).map_err(|e| e.to_string()));
    println!("{:?} {wide:?}", d(&mut wide, 2).map_err(|e| e.to_string()));
    let mut v = vec![Slot { used: false, n: 0 }];
    println!("{:?} {}", a(&mut v, 0), v[0].n);
    println!("{:?} {}", a(&mut v, 3), v[0].used);
    let mut bytes = [0u8; 4];
    println!("{:?} {bytes:?}", b(&mut bytes, 1));
    println!("{:?} {bytes:?}", b(&mut bytes, 3));
    let mut m = HashMap::new();
    m.insert(1, Slot { used: false, n: 0 });
    println!("{:?}", c(&mut m, 1));
    println!("{:?} {}", c(&mut m, 2), m[&1].n);
}
