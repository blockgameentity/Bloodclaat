//! `Result` methods that hand one side on and only use up the other: they take a side with drop
//! work where the other has none.
struct Loud {
    id: u32,
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.id);
    }
}

fn open(id: u32) -> Result<Loud, u32> {
    if id % 2 == 0 { Err(id) } else { Ok(Loud { id }) }
}

fn refuse(id: u32) -> Result<u32, Loud> {
    if id % 2 == 0 { Err(Loud { id }) } else { Ok(id) }
}

fn kept(id: u32) -> Result<u32, u32> {
    let held = open(id).map_err(|e| e + 100)?;
    println!("kept {}", held.id);
    Ok(held.id)
}

fn or_else(id: u32) -> u32 {
    let held = open(id).unwrap_or_else(|e| Loud { id: e + 10 });
    println!("or {}", held.id);
    held.id
}

fn chained(id: u32) -> u32 {
    let a = refuse(id).map(|n| n * 2);
    let b = refuse(id + 2).and_then(|n| if n > 1 { Ok(n) } else { Ok(0) });
    println!("chained");
    a.is_ok() as u32 + b.is_ok() as u32
}

fn sides(id: u32) -> u32 {
    let a = open(id).ok();
    println!("ok {}", a.is_some());
    let b = refuse(id).err();
    println!("err {}", b.is_some());
    id
}

pub fn run() -> String {
    let a = kept(1);
    let b = kept(2);
    println!("-");
    let c = or_else(3) + or_else(4);
    println!("-");
    let d = chained(1) + chained(2);
    println!("-");
    let e = sides(2) + sides(3);
    format!("{a:?} {b:?} {c} {d} {e}\n")
}
