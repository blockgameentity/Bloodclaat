// `if let` whose `else` hands the tested value back, and whose branch moves what it bound into a new one.
#[derive(Debug)]
struct Fault {
    kind: u32,
    text: String,
}

fn specialize<T>(result: Result<T, Fault>, from: u32, to: u32) -> Result<T, Fault> {
    if let Err(e) = result {
        if e.kind == from {
            Err(Fault { kind: to, text: e.text.clone() })
        } else {
            Err(e)
        }
    } else {
        result
    }
}

pub fn run() -> String {
    let mut out = String::new();
    let fault = |kind: u32| Fault { kind, text: format!("at {kind}") };
    out.push_str(&format!("{:?}\n", specialize::<u32>(Ok(5), 1, 2)));
    out.push_str(&format!("{:?}\n", specialize::<u32>(Err(fault(1)), 1, 2)));
    out.push_str(&format!("{:?}\n", specialize::<u32>(Err(fault(3)), 1, 2)));
    out
}
