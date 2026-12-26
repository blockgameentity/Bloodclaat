//! A constant list whose elements are other constants, each a list, some of another module and of another length.

mod people {
    pub const ROUTES: &[(&str, &str)] = &[("GET", "/people"), ("POST", "/people")];
    pub const NONE: &[(&str, &str)] = &[];
}

mod books {
    pub const ROUTES: &[(&str, &str)] = &[("GET", "/books")];
}

const OWN: &[(&str, &str)] = &[("GET", "/"), ("PUT", "/"), ("GET", "/own")];

/// Counted and walked by whoever lists them.
pub const AREAS: &[&[(&str, &str)]] = &[
    people::ROUTES,
    books::ROUTES, // the shortest
    people::NONE,
    OWN,
    &[("HEAD", "/written")],
];

pub const SIZES: &[&[u16]] = &[SMALL, &[7, 8]];
const SMALL: &[u16] = &[1, 2, 3];

pub fn run() -> String {
    let total = AREAS.iter().map(|area| area.len()).sum::<usize>();
    let mut out = format!("{} {total}", AREAS.len());
    for area in AREAS {
        for (method, path) in *area {
            out.push_str(&format!(" {method}{path}"));
        }
    }
    let sum: u16 = SIZES.iter().flat_map(|s| s.iter()).sum();
    out.push_str(&format!(" {sum} {:?} {:?}", SIZES[0], people::ROUTES[1]));
    out
}
