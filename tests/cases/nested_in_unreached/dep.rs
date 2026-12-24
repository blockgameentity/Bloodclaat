// A function declared inside one that the program does not reach, which calls what nothing else
// does, as memchr's `unsafe_ifunc!` in the finders nothing asks for.
pub struct Two(pub u32);

impl Two {
    pub fn find(&self) -> u32 {
        self.0 + 1
    }

    pub fn rfind(&self) -> u32 {
        self.0 + 2
    }
}

pub fn first(n: u32) -> u32 {
    fn pick(n: u32) -> u32 {
        Two(n).find()
    }
    pick(n)
}

/// Nothing calls it, so what it declares goes with it.
pub fn last(n: u32) -> u32 {
    static SEEN: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    SEEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    fn pick(n: u32) -> u32 {
        Two(n).rfind()
    }
    pick(n)
}
