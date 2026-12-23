//! `?`, `Option`, `Result` and the conversions between error types.
use std::ops::ControlFlow;

#[derive(Debug)]
pub struct Low {
    code: u32,
}

#[derive(Debug)]
pub struct High {
    code: u32,
    from_low: bool,
}

impl From<Low> for High {
    fn from(low: Low) -> High {
        High { code: low.code + 1000, from_low: true }
    }
}

pub struct Meters(u32);

impl From<u32> for Meters {
    fn from(n: u32) -> Meters {
        Meters(n)
    }
}

impl From<&u32> for Meters {
    fn from(n: &u32) -> Meters {
        Meters(*n + 1)
    }
}

impl From<&str> for Meters {
    fn from(s: &str) -> Meters {
        Meters(u32::from(s.starts_with("a")))
    }
}

impl From<String> for Meters {
    fn from(s: String) -> Meters {
        Meters(u32::from(s.starts_with("a")) + 7)
    }
}

pub enum Wrapped {
    Low(Low),
    Text(String),
}

fn low(x: u32, log: &mut String) -> Result<u32, Low> {
    log.push_str(&format!("low({x}) "));
    if x % 5 == 4 { Err(Low { code: x }) } else { Ok(x * 2) }
}

fn add(a: u32, b: u32) -> u32 {
    a * 100 + b
}

fn both(x: u32, log: &mut String) -> Result<u32, High> {
    let first = add(low(x, log)?, low(x + 1, log)?);
    let mut total = first;
    for i in 0..3u32 {
        total += low(x + i, log)?;
    }
    low(total, log)?;
    Ok(total + low(x, log)?)
}

fn same(x: u32, log: &mut String) -> Result<u32, Low> {
    Ok(low(x, log)? + 1)
}

fn half(x: u32) -> Option<u32> {
    if x % 2 == 0 { Some(x / 2) } else { None }
}

fn quarter(x: u32) -> Option<u32> {
    let h = half(x)?;
    half(h)
}

fn name(x: u32) -> Option<String> {
    if x > 0 { Some(format!("n{x}")) } else { None }
}

fn greet(x: u32) -> Option<String> {
    let n = name(x)?;
    let mut out = String::new();
    out.push_str(&n);
    out.push_str("!");
    Some(out)
}

fn walk(x: u32) -> ControlFlow<u32, u32> {
    if x > 3 { ControlFlow::Break(x) } else { ControlFlow::Continue(x + 1) }
}

fn steps(x: u32) -> ControlFlow<u32, u32> {
    let a = walk(x)?;
    let b = walk(a)?;
    ControlFlow::Continue(a * 10 + b)
}

fn checked(x: u32) -> Result<u32, String> {
    if x > 6 { Err(format!("big {x}")) } else { Ok(x) }
}

fn length(s: &Option<String>) -> usize {
    s.as_ref().map(|s| s.starts_with("n") as usize).unwrap_or(5)
}

fn maps(x: u32, log: &mut String) -> String {
    let o = half(x);
    let n = name(x);
    let r = checked(x);
    let doubled = o.map(|v| v * 2);
    let chained = o.and_then(half);
    let other = o.or_else(|| half(x + 1));
    let kept = o.filter(|v| *v > 1);
    let owned: Option<String> = n.clone().map(|s| s);
    let labelled = match n.as_ref().map(|s| s.starts_with("n") as u32) {
        Some(found) => found,
        None => 99u32,
    };
    let wide = o.map(u64::from);
    let res: Result<u32, u32> = o.ok_or(x);
    let lazy: Result<u32, String> = o.ok_or_else(|| format!("odd {x}"));
    let back = r.clone().map(|v| v + 1).map_err(|e| e.starts_with("big") as usize);
    let early = o.map(|v| {
        if v > 2 {
            return 7;
        }
        v
    });
    let mut counter = 0;
    let counted = o.map(|v| {
        counter += v;
        v
    });
    log.push_str(&format!("{counter} "));
    let wrapped = r.clone().map_err(Wrapped::Text);
    let w = match wrapped {
        Ok(v) => v,
        Err(Wrapped::Text(t)) => t.starts_with("big") as u32 + 60,
        Err(Wrapped::Low(l)) => l.code,
    };
    let mut slot = name(x);
    let taken = slot.take();
    let gone = slot.is_none();
    let replaced = slot.replace(String::from("new"));
    format!(
        "{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {w} {} {gone} {} {}\n",
        o.is_some(),
        doubled.unwrap_or(77),
        chained.unwrap_or_default(),
        other.unwrap_or_else(|| 55),
        kept.is_none(),
        owned.unwrap_or(String::from("-")),
        labelled,
        length(&n),
        wide.map_or(3, |v| v + 1),
        match res { Ok(v) => v, Err(e) => e + 500 },
        match lazy { Ok(v) => format!("{v}"), Err(e) => e },
        match back { Ok(v) => v as usize, Err(e) => e + 40 },
        early.unwrap_or(0),
        counted.is_some_and(|v| v > 1),
        r.is_ok(),
        r.is_err(),
        r.clone().ok().map(|v| v + 2).unwrap_or(9),
        r.clone().err().unwrap_or_default(),
        r.clone().unwrap_or(31),
        r.clone().unwrap_or_else(|e| e.starts_with("big") as u32),
        r.clone().and_then(|v| checked(v + 3)).unwrap_or(0),
        r.clone().or_else(|e| if e.starts_with("big 7") { Ok::<u32, String>(1) } else { Err(e) }).unwrap_or(2),
        o.zip(half(x + 2)).map(|(a, b)| a + b).unwrap_or(0),
        taken.map_or_else(|| 0, |s| s.starts_with("n") as u32 + 1),
        replaced.is_none(),
        slot.unwrap(),
    )
}

fn sure(x: u32) -> u32 {
    assert_eq!(x, x, "x is {x}");
    assert_ne!(x, x + 1);
    assert!(matches!(x % 2, 0 | 1));
    let Some(n) = name(x + 1) else { return 0 };
    let r: Result<u32, String> = Ok(x);
    let some: Option<u32> = Some(n.starts_with("n") as u32);
    let r2: Result<u32, u32> = if x > 100 { Err(x) } else { Ok(x) };
    match x % 3 {
        0 | 1 | 2 => {}
        _ => unreachable!(),
    }
    if x > 100 {
        todo!();
    }
    if x > 101 {
        unimplemented!("x is {x}");
    }
    r.unwrap() + some.expect("there") + r2.expect("small") + Meters::from("ab").0 + Meters::from(String::from("ab")).0 + u32::from(Meters::from(&x).0 + Meters::from(x).0 > 0)
}

pub fn run() -> String {
    let mut out = String::new();
    for x in 0..8u32 {
        let mut log = String::new();
        match both(x, &mut log) {
            Ok(v) => out.push_str(&format!("ok {v}")),
            Err(e) => out.push_str(&format!("err {} {}", e.code, e.from_low)),
        }
        let s = match same(x, &mut log) {
            Ok(v) => v,
            Err(e) => e.code + 200,
        };
        out.push_str(&format!(" {s} {log}\n"));
        out.push_str(&format!("{} {} ", quarter(x * 2).unwrap_or(100), greet(x).unwrap_or_default()));
        match steps(x) {
            ControlFlow::Continue(v) => out.push_str(&format!("go {v}\n")),
            ControlFlow::Break(v) => out.push_str(&format!("stop {v}\n")),
        }
        let mut log = String::new();
        out.push_str(&maps(x, &mut log));
        out.push_str(&format!("{log}{}\n", sure(x)));
    }
    out
}
