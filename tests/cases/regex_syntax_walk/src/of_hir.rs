use regex_syntax::hir::{self, Hir, HirKind};

struct Calls {
    log: Vec<String>,
    stop: u32,
}

impl Calls {
    fn note(&mut self, what: &str) -> Result<(), String> {
        self.log.push(what.to_string());
        if self.log.len() as u32 == self.stop {
            return Err(format!("stopped at {what}"));
        }
        Ok(())
    }
}

fn kind(h: &Hir) -> &'static str {
    match *h.kind() {
        HirKind::Empty => "empty",
        HirKind::Literal(_) => "literal",
        HirKind::Class(_) => "class",
        HirKind::Look(_) => "look",
        HirKind::Repetition(_) => "repetition",
        HirKind::Capture(_) => "capture",
        HirKind::Concat(_) => "concat",
        HirKind::Alternation(_) => "alternation",
    }
}

impl hir::Visitor for Calls {
    type Output = usize;
    type Err = String;

    fn finish(self) -> Result<usize, String> {
        println!("{}", self.log.join(" "));
        Ok(self.log.len())
    }

    fn start(&mut self) {
        self.log.push("start".to_string());
    }

    fn visit_pre(&mut self, h: &Hir) -> Result<(), String> {
        self.note(&format!("pre:{}", kind(h)))
    }

    fn visit_post(&mut self, h: &Hir) -> Result<(), String> {
        self.note(&format!("post:{}", kind(h)))
    }

    fn visit_alternation_in(&mut self) -> Result<(), String> {
        self.note("alt-in")
    }

    fn visit_concat_in(&mut self) -> Result<(), String> {
        self.note("concat-in")
    }
}

fn run(h: &Hir, stop: u32) {
    match hir::visit(h, Calls { log: Vec::new(), stop }) {
        Ok(n) => println!("ok {n}"),
        Err(e) => println!("{e}"),
    }
}

fn tree() -> Hir {
    let lit = |s: &str| Hir::literal(s.as_bytes());
    let cap = Hir::capture(hir::Capture { index: 1, name: None, sub: Box::new(Hir::concat(vec![lit("a"), Hir::look(hir::Look::Start), lit("b")])) });
    let rep = Hir::repetition(hir::Repetition { min: 0, max: None, greedy: true, sub: Box::new(cap) });
    Hir::concat(vec![rep, lit("xy"), Hir::look(hir::Look::End), Hir::repetition(hir::Repetition { min: 1, max: Some(2), greedy: false, sub: Box::new(Hir::dot(hir::Dot::AnyChar)) })])
}

pub fn run_all() {
    let h = tree();
    run(&h, 0);
    for stop in [1, 2, 5, 9, 14] {
        run(&h, stop);
    }
    println!("{h:?}");
}
