// A method that writes through `&mut`, picked by a `match` beside two numbers and called later: chrono's `Setter`.
#[derive(Debug, Default)]
struct Parsed {
    year: Option<i64>,
    month: Option<i64>,
    day: Option<i64>,
}

fn put(slot: &mut Option<i64>, n: i64) -> Result<(), String> {
    match *slot {
        Some(old) if old != n => Err(format!("{old} is not {n}")),
        _ => {
            *slot = Some(n);
            Ok(())
        }
    }
}

impl Parsed {
    fn set_year(&mut self, n: i64) -> Result<(), String> {
        put(&mut self.year, n)
    }
    fn set_month(&mut self, n: i64) -> Result<(), String> {
        if !(1..=12).contains(&n) {
            return Err("out of range".to_string());
        }
        put(&mut self.month, n)
    }
    fn set_day(&mut self, n: i64) -> Result<(), String> {
        put(&mut self.day, n)
    }
}

enum Part {
    Year,
    Month,
    Day,
    Rest,
}

fn read(parsed: &mut Parsed, mut s: &str, parts: &[Part]) -> Result<(), String> {
    type Setter = fn(&mut Parsed, i64) -> Result<(), String>;
    for part in parts {
        let (width, signed, set): (usize, bool, Setter) = match *part {
            Part::Year => (4, true, Parsed::set_year),
            Part::Month => (2, false, Parsed::set_month),
            Part::Day => (2, false, Parsed::set_day),
            Part::Rest => (usize::MAX, false, Parsed::set_day),
        };
        let width = width.min(s.len());
        let v = if signed && s.starts_with('-') {
            let v = s[1..=width].parse::<i64>().map_err(|e| e.to_string())?;
            s = &s[width + 1..];
            -v
        } else {
            let v = s[..width].parse::<i64>().map_err(|e| e.to_string())?;
            s = &s[width..];
            v
        };
        set(parsed, v)?;
    }
    Ok(())
}

fn main() {
    let all = [Part::Year, Part::Month, Part::Day];
    for s in ["20241231", "-00441301", "-00440315"] {
        let mut parsed = Parsed::default();
        println!("{:?} {:?}", read(&mut parsed, s, &all), parsed);
    }
    let mut parsed = Parsed::default();
    println!("{:?}", read(&mut parsed, "0102", &[Part::Day, Part::Day]));
    println!("{:?} {:?}", read(&mut parsed, "1", &[Part::Rest]), parsed.day);
}
