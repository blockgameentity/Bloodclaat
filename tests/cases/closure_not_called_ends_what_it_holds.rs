use std::sync::Arc;

struct Device {
    name: String,
}

impl Drop for Device {
    fn drop(&mut self) {
        println!("drop {}", self.name);
    }
}

fn device(name: &str, n: u32) -> Device {
    Device { name: format!("{name}{n}") }
}

fn open(device: Device, n: u32) -> Result<String, String> {
    Ok(format!("{} {n}", device.name))
}

fn shared(n: u32) -> Option<Arc<Device>> {
    let held = device("then", n);
    let out = (n != 0).then(|| Arc::new(held));
    println!("made {}", out.is_some());
    out
}

fn chained(n: u32) -> Result<String, String> {
    let held = device("and", n);
    let surface: Result<u32, String> = if n != 0 { Ok(n) } else { Err("no".to_string()) };
    let made = surface.and_then(|s| open(held, s));
    println!("after");
    made
}

fn paired(n: u32) -> Option<(u32, Device)> {
    let held = device("some", n);
    let at = if n != 0 { Some(n) } else { None };
    let out = at.map(|n| (n, held));
    println!("paired {}", out.is_some());
    out
}

fn mapped(n: u32) -> Result<(u32, Device), String> {
    let held = device("ok", n);
    let at: Result<u32, String> = if n != 0 { Ok(n) } else { Err("none".to_string()) };
    let out = at.map(move |n| (n, held));
    println!("mapped {}", out.is_ok());
    out
}

fn main() {
    for n in 0..2 {
        println!("{}", shared(n).map_or(0, |d| d.name.len()));
        println!("{:?}", chained(n));
        println!("{}", paired(n).is_some());
        println!("{}", mapped(n).is_ok());
    }
}
