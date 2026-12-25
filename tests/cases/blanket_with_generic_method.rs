// A generic `impl` of a trait with a generic method is written once, as it stands: a copy of the
// whole `impl` for one type would lose the copies of that method.
trait Source {
    fn first(&self) -> u32;
}

struct Ones;

impl Source for Ones {
    fn first(&self) -> u32 {
        1
    }
}

trait Visitor {
    fn visit(self, n: u32) -> u32;
}

struct Double;

impl Visitor for Double {
    fn visit(self, n: u32) -> u32 {
        2 * n
    }
}

trait Reading {
    fn peek(&self) -> u32;
    fn read<V: Visitor>(&mut self, visitor: V) -> u32;
}

struct Reader<R> {
    source: R,
    done: u32,
}

impl<R: Source> Reading for Reader<R> {
    fn peek(&self) -> u32 {
        self.source.first()
    }
    fn read<V: Visitor>(&mut self, visitor: V) -> u32 {
        self.done += 1;
        visitor.visit(self.source.first()) + self.done
    }
}

fn main() {
    let mut reader = Reader { source: Ones, done: 0 };
    println!("{}", reader.peek());
    println!("{}", reader.read(Double));
}
