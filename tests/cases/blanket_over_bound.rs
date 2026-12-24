// An impl for every type of a trait, with a method: written for each struct that has the bound, by
// an impl of its own, as tracing-subscriber's `FormatFields` over `MakeVisitor`.
trait Visit {
    fn visit(&mut self, n: u32);
    fn finish(self) -> String;
}

trait MakeVisitor {
    type Visitor: Visit;
    fn make_visitor(&self, start: u32) -> Self::Visitor;
}

trait FormatFields {
    fn format_fields<R: Record>(&self, start: u32, fields: &R) -> String;

    fn name(&self) -> &'static str {
        "fields"
    }
}

impl<M> FormatFields for M
where
    M: MakeVisitor,
{
    fn format_fields<R: Record>(&self, start: u32, fields: &R) -> String {
        let mut v = self.make_visitor(start);
        v.visit(fields.first());
        v.visit(fields.second());
        v.finish()
    }
}

trait Record {
    fn first(&self) -> u32;
    fn second(&self) -> u32;
}

struct Two(u32, u32);

impl Record for Two {
    fn first(&self) -> u32 {
        self.0
    }
    fn second(&self) -> u32 {
        self.1
    }
}


struct Sum {
    total: u32,
}

impl Visit for Sum {
    fn visit(&mut self, n: u32) {
        self.total += n;
    }
    fn finish(self) -> String {
        format!("total {}", self.total)
    }
}

struct DefaultFields;

impl MakeVisitor for DefaultFields {
    type Visitor = Sum;
    fn make_visitor(&self, start: u32) -> Sum {
        Sum { total: start }
    }
}

struct Layer<N> {
    fields: N,
}

impl<N: FormatFields> Layer<N> {
    fn show(&self, start: u32) -> String {
        let shown = self.fields.format_fields(start, &Two(3, 4));
        format!("{}: {}", self.fields.name(), shown)
    }
}

fn main() {
    let layer = Layer { fields: DefaultFields };
    println!("{}", layer.show(10));
    println!("{}", layer.show(1));
}
