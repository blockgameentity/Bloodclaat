// Structs that begin with a header, boxed, kept as pointers to it and cast back.

mod handlers {
    #[repr(C)]
    pub struct Kind {
        pub wide: bool,
    }

    #[repr(C)]
    struct Add {
        wide: bool,
        by: u32,
    }

    #[repr(C)]
    struct Twice {
        wide: bool,
        inner: [(Run, *const Kind); 2],
    }

    pub type Run = fn(*const Kind, u32) -> u32;

    fn add(header: *const Kind, x: u32) -> u32 {
        let this = unsafe { &*(header as *const Add) };
        if this.wide { x + this.by * 100 } else { x + this.by }
    }

    pub struct Pair {
        first: (Run, &'static Kind),
        times: u32,
    }

    pub fn pair(first: (Run, &'static Kind)) -> (Run, Pair) {
        (add as Run, Pair { first, times: 2 })
    }

    fn twice(header: *const Kind, x: u32) -> u32 {
        let this = unsafe { &*(header as *const Twice) };
        let (run, first) = this.inner[0];
        let y = run(first, x);
        let (run, second) = this.inner[1];
        run(second, y)
    }

    fn boxed<T>((run, kind): (Run, T)) -> (Run, *const Kind) {
        (run, Box::into_raw(Box::new(kind)) as *const Kind)
    }

    #[repr(C)]
    struct Nothing {
        wide: bool,
    }

    static NOTHING: Nothing = Nothing { wide: false };

    fn nothing(header: *const Kind, x: u32) -> u32 {
        let this = unsafe { &*header };
        if this.wide { x } else { x * 1000 }
    }

    pub fn literal() -> (Run, &'static Kind) {
        let made = Box::into_raw(Box::new(Add { wide: false, by: 8 })) as *const Kind;
        (add as Run, unsafe { &*made })
    }

    pub fn empty() -> (Run, &'static Kind) {
        (nothing, unsafe { &*(&NOTHING as *const _ as *const Kind) })
    }

    pub fn table() -> Vec<(Run, *const Kind)> {
        let mut all = vec![
            boxed((add as Run, Add { wide: false, by: 3 })),
            boxed((add as Run, Add { wide: true, by: 4 })),
        ];
        let a = boxed((add as Run, Add { wide: false, by: 5 }));
        let b = boxed((add as Run, Add { wide: true, by: 6 }));
        all.push(boxed((twice as Run, Twice { wide: true, inner: [a, b] })));
        all
    }
}

mod based {
    #[repr(C)]
    pub struct Base {
        pub run: fn(*const Base) -> u32,
        pub code: u32,
    }

    #[repr(C)]
    struct Scaled {
        base: Base,
        by: u32,
    }

    #[repr(C)]
    struct Plain {
        base: Base,
    }

    fn scaled(header: *const Base) -> u32 {
        let this = unsafe { &*(header as *const Scaled) };
        this.base.code * this.by
    }

    fn plain(header: *const Base) -> u32 {
        let this = unsafe { &*(header as *const Plain) };
        this.base.code
    }

    pub fn table() -> Vec<&'static Base> {
        let mut all: Vec<&'static Base> = Vec::new();
        let first = Box::into_raw(Box::new(Scaled { base: Base { run: scaled, code: 7 }, by: 6 })) as *const Base;
        all.push(unsafe { &*first });
        let second = Box::into_raw(Box::new(Plain { base: Base { run: plain, code: 9 } })) as *const Base;
        all.push(unsafe { &*second });
        all
    }
}

fn main() {
    let _ = handlers::pair(handlers::empty());
    let (run, kind) = handlers::literal();
    println!("{}", run(kind, 1));
    let (run, kind) = handlers::empty();
    println!("{}", run(kind, 2));
    for (run, kind) in handlers::table() {
        let wide = unsafe { (*kind).wide };
        println!("{wide} {}", run(kind, 1));
    }
    for one in based::table() {
        println!("{} {}", one.code, (one.run)(one));
    }
}
