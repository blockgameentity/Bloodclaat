//! `*v.get_mut(i).ok_or(..)? = x`: the element is assigned where there is one, and what is assigned
//! is worked out first, as Rust does, also where there is none.
fn said(log: &mut Vec<String>, s: &str) -> String {
    log.push(format!("said {s}"));
    s.to_uppercase()
}

fn set(args: &mut Vec<String>, log: &mut Vec<String>, i: usize, value: &str) -> Result<(), String> {
    *args.get_mut(i + 1).ok_or("no option")? = said(log, value);
    Ok(())
}

fn swap_flag(args: &mut Vec<String>) -> Result<(), String> {
    let replace = |args: &mut Vec<String>, flag: &str, value: &str| -> Result<(), String> {
        let i = args.iter().position(|a| a == flag).ok_or("missing device")?;
        *args.get_mut(i + 1).ok_or_else(|| format!("option of {flag}"))? = value.into();
        Ok(())
    };
    replace(args, "-a", "one")?;
    replace(args, "-b", "two")?;
    replace(args, "-c", "three")
}

pub fn run() -> String {
    let mut out = String::new();
    let mut log = Vec::new();
    let mut args = vec!["x".to_string(), "y".to_string()];
    out += &format!("{:?}\n", set(&mut args, &mut log, 0, "new"));
    out += &format!("{:?}\n", set(&mut args, &mut log, 1, "far"));
    out += &format!("{args:?} {log:?}\n");
    let mut flags: Vec<String> = ["-a", "1", "-b", "2", "-c"].iter().map(|s| s.to_string()).collect();
    out += &format!("{:?}\n", swap_flag(&mut flags));
    out += &format!("{flags:?}\n");
    let mut n = [1u32, 2, 3];
    let mut add = |i: usize| -> Option<()> {
        *n.get_mut(i)? += 5;
        Some(())
    };
    out += &format!("{:?} {:?}\n", add(1), add(9));
    out += &format!("{n:?}\n");
    out
}
