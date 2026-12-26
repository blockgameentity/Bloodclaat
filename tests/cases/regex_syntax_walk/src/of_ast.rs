use regex_syntax::ast::{self, Ast};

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

fn kind(a: &Ast) -> &'static str {
    match *a {
        Ast::Empty(_) => "empty",
        Ast::Literal(_) => "literal",
        Ast::ClassBracketed(_) => "class",
        Ast::Repetition(_) => "repetition",
        Ast::Group(_) => "group",
        Ast::Concat(_) => "concat",
        Ast::Alternation(_) => "alternation",
        _ => "other",
    }
}

fn item(i: &ast::ClassSetItem) -> &'static str {
    match *i {
        ast::ClassSetItem::Empty(_) => "empty",
        ast::ClassSetItem::Literal(_) => "literal",
        ast::ClassSetItem::Range(_) => "range",
        ast::ClassSetItem::Bracketed(_) => "bracketed",
        ast::ClassSetItem::Union(_) => "union",
        _ => "other",
    }
}

impl ast::Visitor for Calls {
    type Output = usize;
    type Err = String;

    fn finish(self) -> Result<usize, String> {
        println!("{}", self.log.join(" "));
        Ok(self.log.len())
    }

    fn start(&mut self) {
        self.log.push("start".to_string());
    }

    fn visit_pre(&mut self, a: &Ast) -> Result<(), String> {
        self.note(&format!("pre:{}", kind(a)))
    }

    fn visit_post(&mut self, a: &Ast) -> Result<(), String> {
        self.note(&format!("post:{}", kind(a)))
    }

    fn visit_alternation_in(&mut self) -> Result<(), String> {
        self.note("alt-in")
    }

    fn visit_concat_in(&mut self) -> Result<(), String> {
        self.note("concat-in")
    }

    fn visit_class_set_item_pre(&mut self, i: &ast::ClassSetItem) -> Result<(), String> {
        self.note(&format!("ipre:{}", item(i)))
    }

    fn visit_class_set_item_post(&mut self, i: &ast::ClassSetItem) -> Result<(), String> {
        self.note(&format!("ipost:{}", item(i)))
    }

    fn visit_class_set_binary_op_pre(&mut self, _op: &ast::ClassSetBinaryOp) -> Result<(), String> {
        self.note("opre")
    }

    fn visit_class_set_binary_op_in(&mut self, _op: &ast::ClassSetBinaryOp) -> Result<(), String> {
        self.note("oin")
    }

    fn visit_class_set_binary_op_post(&mut self, _op: &ast::ClassSetBinaryOp) -> Result<(), String> {
        self.note("opost")
    }
}

fn run(a: &Ast, stop: u32) {
    match ast::visit(a, Calls { log: Vec::new(), stop }) {
        Ok(n) => println!("ok {n}"),
        Err(e) => println!("{e}"),
    }
}

fn span() -> ast::Span {
    ast::Span::splat(ast::Position::new(0, 1, 1))
}

fn lit(c: char) -> ast::Literal {
    ast::Literal { span: span(), kind: ast::LiteralKind::Verbatim, c }
}

fn tree() -> Ast {
    let range = ast::ClassSetItem::Range(ast::ClassSetRange { span: span(), start: lit('a'), end: lit('z') });
    let inner = ast::ClassBracketed { span: span(), negated: true, kind: ast::ClassSet::Item(ast::ClassSetItem::Literal(lit('q'))) };
    let union = ast::ClassSetItem::Union(ast::ClassSetUnion { span: span(), items: vec![range, ast::ClassSetItem::Bracketed(Box::new(inner))] });
    let op = ast::ClassSetBinaryOp {
        span: span(),
        kind: ast::ClassSetBinaryOpKind::Difference,
        lhs: Box::new(ast::ClassSet::Item(union)),
        rhs: Box::new(ast::ClassSet::Item(ast::ClassSetItem::Literal(lit('x')))),
    };
    let class = Ast::class_bracketed(ast::ClassBracketed { span: span(), negated: false, kind: ast::ClassSet::BinaryOp(op) });
    let group = Ast::group(ast::Group { span: span(), kind: ast::GroupKind::CaptureIndex(1), ast: Box::new(Ast::literal(lit('g'))) });
    let alt = Ast::alternation(ast::Alternation { span: span(), asts: vec![group, Ast::empty(span()), class] });
    let rep = Ast::repetition(ast::Repetition {
        span: span(),
        op: ast::RepetitionOp { span: span(), kind: ast::RepetitionKind::ZeroOrMore },
        greedy: true,
        ast: Box::new(alt),
    });
    Ast::concat(ast::Concat { span: span(), asts: vec![rep, Ast::literal(lit('t'))] })
}

pub fn run_all() {
    let a = tree();
    run(&a, 0);
    for stop in [1, 5, 9, 14, 17, 20, 23, 30] {
        run(&a, stop);
    }
    std::mem::forget(a);
}
