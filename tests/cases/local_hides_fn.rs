// A parameter or local named as a function of its module does not take the function's place.
mod m {
    pub fn addr(n: u64) -> u64 {
        n + 100
    }

    pub fn with_addr(n: u64, addr: u64) -> u64 {
        self::addr(n) * 1000 + addr
    }

    pub fn later() -> u64 {
        let addr = crate::m::addr(1);
        let again = self::addr(addr);
        addr + again
    }
}

fn main() {
    println!("{} {}", m::with_addr(2, 7), m::later());
}
