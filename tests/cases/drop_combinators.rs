//! `Option` and `Result` methods that keep or end a value with drop work.

struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn then_some(ok: bool) -> u32 {
    let kept = ok.then_some(Noisy(1));
    println!("made");
    kept.map_or(0, |n| n.0)
}

fn or(found: Option<Noisy>) -> u32 {
    let got = found.unwrap_or(Noisy(2));
    println!("chose {}", got.0);
    got.0
}

fn or_of(found: Result<Noisy, Noisy>) -> u32 {
    let got = found.unwrap_or(Noisy(3));
    println!("chose {}", got.0);
    got.0
}

fn map_or(found: Option<u32>) -> u32 {
    let got = found.map_or(Noisy(4), |n| Noisy(n));
    println!("chose {}", got.0);
    got.0
}


fn refused(found: Result<Noisy, u32>) -> Result<u32, u32> {
    let got = found.map_err(|e| {
        println!("refused {e}");
        e + 1
    })?;
    Ok(got.0)
}

fn other(found: Option<u32>) -> u32 {
    let got = found.map(Noisy).or_else(|| Some(Noisy(6)));
    println!("other");
    got.map_or(0, |n| n.0)
}

pub fn run() -> String {
    format!(
        "{} {} {} {} {} {} {} {} {:?} {:?} {} {} {:?} {:?}",
        then_some(true),
        then_some(false),
        or(Some(Noisy(10))),
        or(None),
        or_of(Ok(Noisy(11))),
        or_of(Err(Noisy(12))),
        map_or(Some(13)),
        map_or(None),
        refused(Ok(Noisy(15))),
        refused(Err(16)),
        other(Some(17)),
        other(None),
        early(None, false),
        early(Some(Noisy(22)), true),
    )
}

fn early(found: Option<Noisy>, stop: bool) -> Result<u32, u32> {
    let got = found.unwrap_or(Noisy(20));
    let second = stop.then_some(Noisy(21)).ok_or(1u32)?;
    Ok(got.0 + second.0)
}
