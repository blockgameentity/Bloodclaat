// Unions of integers and pointers, as Vulkan's `DeviceOrHostAddressKHR` is: their fields share bits.

pub type DeviceAddress = u64;

#[repr(C)]
#[derive(Clone, Copy)]
pub union Address {
    pub device: DeviceAddress,
    pub host: *const u8,
}

impl Default for Address {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
union Word {
    whole: u32,
    half: u16,
    low: u8,
    signed: i32,
    real: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Geometry {
    data: Address,
    count: u32,
}

impl Geometry {
    fn data(mut self, data: Address) -> Self {
        self.data = data;
        self
    }
}

fn main() {
    let address = Address { device: 0x1000 };
    let geometry = Geometry { count: 3, ..Default::default() }.data(address);
    unsafe { println!("{:x} {} {}", geometry.data.device, geometry.data.host as usize, geometry.count) };
    let empty = Geometry::default();
    unsafe { println!("{}", empty.data.device) };
    let mut host = Address { host: std::ptr::null() };
    host.device = 77;
    unsafe { println!("{}", host.host as usize) };
    let mut word = Word { whole: 0x11223344 };
    unsafe {
        println!("{:x} {:x}", word.half, word.low);
        word.low = 0xff;
        println!("{:x} {}", word.whole, word.signed);
        word.real = 1.5;
        println!("{:x}", word.whole);
        word.signed = -2;
        println!("{:x} {}", word.whole, word.half);
    }
    let size = std::mem::size_of::<Word>() + std::mem::size_of::<Geometry>();
    println!("{size}");
}
