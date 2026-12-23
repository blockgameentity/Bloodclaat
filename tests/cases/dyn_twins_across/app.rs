use base::{Line, Value};

pub fn run() -> String {
    let owned = String::from("owned");
    let count: usize = 32;
    let values: [&dyn Value; 3] = [&owned, &count, &7u64];
    let mut line = Line(String::new());
    for v in values {
        v.record(&mut line);
    }
    line.0
}
