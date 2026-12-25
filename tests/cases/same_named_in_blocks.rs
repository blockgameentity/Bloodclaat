// Two structs of one name in blocks of one function are two types, which rustc prints alike and
// rustdoc lists neither of. Where the dump numbers them apart (`tools/names-apart`) each is its
// own; where it does not, the type is a gap, never one for the other.
//@ gap: impl Named: type Own
trait Named {
    fn name(&self) -> u32;
}

macro_rules! named {
    ($add:expr) => {{
        struct Own(u32);
        impl Named for Own {
            fn name(&self) -> u32 {
                self.0 + $add
            }
        }
        Own(1).name()
    }};
}


// Numbered apart too, as the dump of the whole file is once `main` asks for it.
fn run() {
    {
        struct Held(u32);
        impl Drop for Held {
            fn drop(&mut self) {
                println!("drop {}", self.0);
            }
        }
        let _held = Held(1);
    }
    {
        struct Held(u32);
        let held = Held(2);
        println!("{}", held.0);
    }
}

fn main() {
    let small = named!(100);
    let large = named!(200);
    let third = named!(300);
    println!("{small} {large} {third}");
    run();
}
