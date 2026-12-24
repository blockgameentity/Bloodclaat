// A bound a function could satisfy makes what takes it copy-only; a generic caller has only its
// own parameter to give.
trait Make {
    fn make(&self) -> u32;
}

impl<F: Fn() -> u32> Make for F {
    fn make(&self) -> u32 {
        self()
    }
}

struct Fixed(u32);

impl Make for Fixed {
    fn make(&self) -> u32 {
        self.0
    }
}

struct Layer<W> {
    writer: W,
    name: String,
}

impl<W: Make> Layer<W> {
    fn label(&self, n: u32) -> String {
        format!("{} {}", self.name, n)
    }
}

trait Event {
    fn on_event(&self, n: u32) -> String;
}

impl<W: Make> Event for Layer<W> {
    fn on_event(&self, n: u32) -> String {
        self.label(n + self.writer.make())
    }
}

fn main() {
    let layer = Layer { writer: Fixed(4), name: String::from("fixed") };
    println!("{}", layer.on_event(3));
    println!("{}", layer.label(1));
}
