use std::sync::Arc;

struct Device {
    id: u32,
}

impl Drop for Device {
    fn drop(&mut self) {
        println!("drop device {}", self.id);
    }
}

struct Ring {
    device: Arc<Device>,
}

fn show(d: &Device) -> u32 {
    d.id
}

impl Ring {
    fn id_of(&self) -> u32 {
        let d: &Device = &self.device;
        d.id
    }

    fn id(&self) -> u32 {
        show(&self.device)
    }
}

fn run(ring: &Ring) {
    println!("{} {}", ring.device.id, ring.id());
    let held = &ring.device;
    let again: &Device = &ring.device;
    println!("{} {}", held.id, again.id);
    println!("{} {}", show(&ring.device), ring.id_of());
    if ring.device.id > 0 {
        println!("positive");
    }
}

fn main() {
    let r = Ring { device: Arc::new(Device { id: 7 }) };
    let other = Arc::clone(&r.device);
    println!("{}", show(&other));
    run(&r);
    println!("after");
}
