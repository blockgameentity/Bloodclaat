use base::Line;

#[derive(Debug)]
struct Mine {
    n: u8,
}

pub fn run() -> String {
    let mut line = Line(String::new());
    line.record(&Mine { n: 3 });
    line.record(&"word");
    line.count(5);
    line.0
}
