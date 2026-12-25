// Handlers that begin alike, kept in a table a static holds, as iced's: the functions read through a
// pointer to the first part are numbers in the table as where they are made.
type DecodeFn = fn(*const Handler, &mut u32);

#[repr(C)]
struct Handler {
    has_modrm: bool,
}

#[repr(C)]
struct Invalid {
    has_modrm: bool,
}

impl Invalid {
    fn decode(_this: *const Handler, out: &mut u32) {
        *out += 100;
    }
}

#[repr(C)]
struct Simple {
    has_modrm: bool,
    code: u32,
}

impl Simple {
    fn new(code: u32) -> (DecodeFn, Self) {
        (Simple::decode, Simple { has_modrm: false, code })
    }
    fn decode(this: *const Handler, out: &mut u32) {
        let this = unsafe { &*(this as *const Self) };
        *out += this.code;
    }
}

static NULL: Invalid = Invalid { has_modrm: false };
static ONE: Simple = Simple { has_modrm: false, code: 1 };
static THREE: Simple = Simple { has_modrm: false, code: 3 };
static TABLE: std::sync::OnceLock<Group> = std::sync::OnceLock::new();

fn null_handler() -> (DecodeFn, &'static Handler) {
    (Invalid::decode, unsafe { &*(&NULL as *const _ as *const Handler) })
}

struct Group {
    table: Box<[(DecodeFn, &'static Handler); 4]>,
}

fn build() -> Group {
    let mut list: Vec<(DecodeFn, &'static Handler)> = Vec::new();
    for i in 0..4u32 {
        if i % 2 == 0 {
            list.push(null_handler());
        } else {
            let (decode, handler) = Simple::new(i);
            let handler: &'static Simple = if handler.code == 1 { &ONE } else { &THREE };
            list.push((decode, unsafe { &*(handler as *const Simple as *const Handler) }));
        }
    }
    Group { table: list.into_boxed_slice().try_into().ok().unwrap() }
}

fn main() {
    let group = TABLE.get_or_init(build);
    let mut out = 0;
    for i in 0..4 {
        let (decode, handler) = group.table[i];
        decode(handler, &mut out);
        println!("{} {out}", handler.has_modrm);
    }
}
