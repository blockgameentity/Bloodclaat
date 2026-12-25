// Two structs of one name in blocks of one function, where no method name shows twice and the dump
// does not number them apart: a gap, seen by the two declarations. Only one of them has an `impl`,
// which would become both's.
//@ gap: type run::Held_run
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
    run();
}
