// `dyn` of a trait whose parameters all have defaults: `dyn Visit` is `dyn Visit<()>`.

trait Visit<T = ()> {
    fn leaf(&mut self, name: &str, size: u32) {
        let _ = (name, size);
    }
    fn finish(&self) -> u32;
}

// A block that takes any argument, on a type without parameters.
struct Total {
    sum: u32,
}

impl<T> Visit<T> for Total {
    fn leaf(&mut self, _name: &str, size: u32) {
        self.sum += size;
    }
    fn finish(&self) -> u32 {
        self.sum
    }
}

// A block for the default argument alone.
struct Names {
    all: String,
}

impl Visit for Names {
    fn leaf(&mut self, name: &str, _size: u32) {
        self.all.push_str(name);
    }
    fn finish(&self) -> u32 {
        self.all.len() as u32
    }
}

// A block for another argument, which is no variant of `dyn Visit`.
impl Visit<String> for Names {
    fn finish(&self) -> u32 {
        1000
    }
}

struct Nothing;

impl<T> Visit<T> for Nothing {
    fn finish(&self) -> u32 {
        7
    }
}

trait Widget {
    fn operate(&mut self, visit: &mut dyn Visit);
}

struct Button(u32);
struct Row(Vec<Box<dyn Widget>>);

impl Widget for Button {
    fn operate(&mut self, visit: &mut dyn Visit) {
        self.0 += 1;
        visit.leaf("button.", self.0);
    }
}

impl Widget for Row {
    fn operate(&mut self, visit: &mut dyn Visit) {
        for child in &mut self.0 {
            child.operate(visit);
        }
        visit.leaf("row.", 1);
    }
}

fn main() {
    let mut row = Row(vec![Box::new(Button(10)), Box::new(Button(20))]);
    let mut total = Total { sum: 0 };
    let mut names = Names { all: String::new() };
    let mut nothing = Nothing;
    row.operate(&mut total);
    row.operate(&mut names);
    row.operate(&mut nothing);
    println!("{}", Visit::<()>::finish(&names));
    println!("{}", names.all);
    let mut all: Vec<Box<dyn Visit>> = vec![Box::new(total), Box::new(names), Box::new(nothing)];
    for v in &mut all {
        row.operate(v.as_mut());
    }
    for v in &all {
        println!("{}", v.finish());
    }
}
