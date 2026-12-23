// What rustdoc lists and rustc never compiles is no item of the program.
#![allow(unexpected_cfgs)]

#[cfg(doc)]
pub mod not_implemented {
    macro_rules! not_implemented {
        ($func:ident) => {
            pub fn $func() {
                unimplemented!()
            }
        };
    }
    not_implemented!(malloc);
    not_implemented!(free);
}

#[cfg(doc)]
pub fn described() {}

#[cfg(any(doc, not(doc)))]
pub fn there() -> u32 {
    7
}

fn main() {
    println!("{}", there());
}
