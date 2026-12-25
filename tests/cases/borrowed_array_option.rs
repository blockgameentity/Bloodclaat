//! An `Option` of an array lent as one of a slice, as by `as_ref().map(|a| a.as_slice())`.

struct Device {
    dedicated: bool,
}

impl Device {
    fn sharing(&self) -> Option<[u32; 2]> {
        self.dedicated.then_some([1, 2])
    }
}

struct Buffer {
    used: u32,
}

fn inner(families: Option<&[u32]>) -> Result<Buffer, String> {
    let mut used = 0;
    if let Some(families) = families
        && families.len() > 1
    {
        used = families.iter().sum();
    }
    Ok(Buffer { used })
}

fn make(device: &Device) -> Result<u32, String> {
    let shared = device.sharing();
    let buffer = inner(shared.as_ref().map(|f| f.as_slice()))?;
    Ok(buffer.used)
}

pub fn run() -> String {
    let a = Device { dedicated: true };
    let b = Device { dedicated: false };
    format!("{:?} {:?}", make(&a), make(&b))
}
