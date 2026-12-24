// An impl for an array longer than a Blood type can be, as hex writes them: nothing reaches it.
trait Tag {
    fn tag() -> u32;
}

impl Tag for [u8; 4] {
    fn tag() -> u32 {
        1
    }
}

impl Tag for [u8; 4294967296] {
    fn tag() -> u32 {
        2
    }
}

fn main() {
    println!("{}", <[u8; 4]>::tag());
}
