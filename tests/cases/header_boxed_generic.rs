//! Handlers boxed by a generic function and kept as pointers to the struct they begin with, as
//! `iced_x86`'s are, one of which calls another.

mod table {
    #[repr(C)]
    pub struct Handler {
        pub has_modrm: bool,
    }

    pub type Decode = fn(*const Handler, &mut Vec<String>);

    #[repr(C)]
    struct Register {
        has_modrm: bool,
        code: u64,
    }

    #[repr(C)]
    struct Nested {
        has_modrm: bool,
        sub: (Decode, &'static Handler),
    }

    fn register(this: *const Handler, out: &mut Vec<String>) {
        let this = unsafe { &*(this as *const Register) };
        out.push(format!("{} {}", this.code, this.has_modrm));
    }

    fn nested(this: *const Handler, out: &mut Vec<String>) {
        let this = unsafe { &*(this as *const Nested) };
        let (decode, handler) = this.sub;
        if handler.has_modrm {
            out.push("modrm".to_string());
        }
        (decode)(handler, out);
    }

    fn boxed<T>((decode, handler): (Decode, T)) -> (Decode, &'static Handler) {
        (decode, unsafe { &*(Box::into_raw(Box::new(handler)) as *const Handler) })
    }

    pub fn all() -> Vec<(Decode, &'static Handler)> {
        let inner = boxed((register as Decode, Register { has_modrm: true, code: 5 }));
        vec![
            boxed((register as Decode, Register { has_modrm: false, code: 9 })),
            boxed((nested as Decode, Nested { has_modrm: false, sub: inner })),
        ]
    }
}

fn main() {
    let mut out = Vec::new();
    for (decode, handler) in table::all() {
        decode(handler, &mut out);
    }
    println!("{}", out.join("; "));
}
