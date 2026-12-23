// A `&'static dyn` in a struct or a variant holds its value.
trait Speak: Sync {
    fn speak(&self) -> String;
}

struct Quiet(u32);

impl Speak for Quiet {
    fn speak(&self) -> String {
        format!("quiet {}", self.0)
    }
}

static NOBODY: Quiet = Quiet(7);

enum Kind {
    Global(&'static dyn Speak),
    Owned(u32),
}

struct Dispatch {
    kind: Kind,
    other: &'static dyn Speak,
}

static NONE: Dispatch = Dispatch { kind: Kind::Global(&NOBODY), other: &NOBODY };

fn none() -> Dispatch {
    Dispatch { kind: Kind::Global(&NOBODY), other: &NOBODY }
}

fn speaker(d: &Dispatch) -> &dyn Speak {
    match d.kind {
        Kind::Global(s) => s,
        Kind::Owned(_) => d.other,
    }
}

fn main() {
    let d = none();
    println!("{}", speaker(&d).speak());
    println!("{}", speaker(&NONE).speak());
    let owned = Dispatch { kind: Kind::Owned(1), other: &NOBODY };
    println!("{}", speaker(&owned).speak());
}
