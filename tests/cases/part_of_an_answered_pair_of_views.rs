// A `&'static dyn` out of a pair that a call answers, kept in a struct, as tracing-log compares the call site of an
// event with that of its level.
trait Site {
    fn name(&self) -> String;
}
struct Named(&'static str);
impl Site for Named {
    fn name(&self) -> String {
        self.0.to_string()
    }
}
struct Fields {
    count: u32,
}
static INFO: Named = Named("info");
static WARN: Named = Named("warn");
static FIELDS: Fields = Fields { count: 3 };

struct Identifier(&'static dyn Site);
impl PartialEq for Identifier {
    fn eq(&self, other: &Self) -> bool {
        self.0.name() == other.0.name()
    }
}
fn level(n: u32) -> (&'static dyn Site, &'static Fields) {
    match n {
        0 => (&INFO, &FIELDS),
        _ => (&WARN, &FIELDS),
    }
}
fn is_level(id: Identifier, n: u32) -> bool {
    id == Identifier(level(n).0)
}

fn main() {
    println!("{} {}", is_level(Identifier(&INFO), 0), is_level(Identifier(&INFO), 1));
    let kept = Identifier(level(1).0);
    println!("{} {}", kept.0.name(), level(1).1.count);
}
