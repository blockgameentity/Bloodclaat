//! A method that answers a reference to what a counted `Arc` holds.
use std::sync::Arc;

struct Device {
    name: u32,
    queues: Vec<u32>,
}

impl Drop for Device {
    fn drop(&mut self) {
        println!("drop {}", self.name);
    }
}

struct Owner {
    device: Arc<Device>,
}

impl Owner {
    fn device(&self) -> &Device {
        &self.device
    }
}

fn total(d: &Device) -> u32 {
    d.queues.iter().sum()
}

fn use_it(owner: Owner, stop: bool) -> Result<u32, u32> {
    let d = owner.device();
    let first = total(d) + total(owner.device()) + owner.device().name;
    println!("{}", d.queues.len());
    if stop {
        return Err(first);
    }
    Ok(first)
}

pub fn run() -> String {
    let device = Arc::new(Device { name: 1, queues: vec![2, 3] });
    let owner = Owner { device: Arc::clone(&device) };
    let other = Owner { device };
    let a = use_it(owner, true);
    println!("one left");
    let b = use_it(other, false);
    format!("{a:?} {b:?}")
}
