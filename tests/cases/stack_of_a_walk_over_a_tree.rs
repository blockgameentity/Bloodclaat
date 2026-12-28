//! Walks over trees that keep in a stack the node lent and an enum of the element lent and those after it.
#[derive(Clone, Debug)]
enum Kind {
    Leaf(char),
    Rep(Rep),
    Concat(Vec<Hir>),
    Alt(Vec<Hir>),
}
#[derive(Clone, Debug)]
struct Hir {
    kind: Kind,
    n: usize,
}
#[derive(Clone, Debug)]
struct Rep {
    max: u32,
    sub: Box<Hir>,
}
impl Hir {
    fn kind(&self) -> &Kind {
        &self.kind
    }
}
trait Visitor {
    type Output;
    type Err;
    fn finish(self) -> Result<Self::Output, Self::Err>;
    fn start(&mut self) {}
    fn pre(&mut self, _h: &Hir) -> Result<(), Self::Err> {
        Ok(())
    }
    fn post(&mut self, _h: &Hir) -> Result<(), Self::Err> {
        Ok(())
    }
    fn alt_in(&mut self) -> Result<(), Self::Err> {
        Ok(())
    }
}
struct Heap<'a> {
    stack: Vec<(&'a Hir, Frame<'a>)>,
}
enum Frame<'a> {
    Rep(&'a Rep),
    Concat { head: &'a Hir, tail: &'a [Hir] },
    Alt { head: &'a Hir, tail: &'a [Hir] },
}
fn visit<V: Visitor>(hir: &Hir, visitor: V) -> Result<V::Output, V::Err> {
    Heap::new().visit(hir, visitor)
}
impl<'a> Heap<'a> {
    fn new() -> Heap<'a> {
        Heap { stack: vec![] }
    }
    fn visit<V: Visitor>(&mut self, mut hir: &'a Hir, mut visitor: V) -> Result<V::Output, V::Err> {
        self.stack.clear();
        visitor.start();
        loop {
            visitor.pre(hir)?;
            if let Some(x) = self.induct(hir) {
                let child = x.child();
                self.stack.push((hir, x));
                hir = child;
                continue;
            }
            visitor.post(hir)?;
            loop {
                let (post_hir, frame) = match self.stack.pop() {
                    None => return visitor.finish(),
                    Some((p, f)) => (p, f),
                };
                if let Some(x) = self.pop(frame) {
                    match x {
                        Frame::Alt { .. } => visitor.alt_in()?,
                        _ => {}
                    }
                    hir = x.child();
                    self.stack.push((post_hir, x));
                    break;
                }
                visitor.post(post_hir)?;
            }
        }
    }
    fn induct(&mut self, hir: &'a Hir) -> Option<Frame<'a>> {
        match *hir.kind() {
            Kind::Rep(ref x) => Some(Frame::Rep(x)),
            Kind::Concat(ref x) if x.is_empty() => None,
            Kind::Concat(ref x) => Some(Frame::Concat {
                head: &x[0],
                tail: &x[1..],
            }),
            Kind::Alt(ref x) if x.is_empty() => None,
            Kind::Alt(ref x) => Some(Frame::Alt {
                head: &x[0],
                tail: &x[1..],
            }),
            _ => None,
        }
    }
    fn pop(&self, induct: Frame<'a>) -> Option<Frame<'a>> {
        match induct {
            Frame::Rep(_) => None,
            Frame::Concat { tail, .. } => {
                if tail.is_empty() {
                    None
                } else {
                    Some(Frame::Concat {
                        head: &tail[0],
                        tail: &tail[1..],
                    })
                }
            }
            Frame::Alt { tail, .. } => {
                if tail.is_empty() {
                    None
                } else {
                    Some(Frame::Alt {
                        head: &tail[0],
                        tail: &tail[1..],
                    })
                }
            }
        }
    }
}
impl<'a> Frame<'a> {
    fn child(&self) -> &'a Hir {
        match *self {
            Frame::Rep(rep) => &rep.sub,
            Frame::Concat { head, .. } => head,
            Frame::Alt { head, .. } => head,
        }
    }
}
struct Print {
    out: String,
    left: u32,
}
impl Visitor for Print {
    type Output = String;
    type Err = String;
    fn start(&mut self) {
        self.out.push('^');
    }
    fn finish(self) -> Result<String, String> {
        Ok(self.out)
    }
    fn pre(&mut self, h: &Hir) -> Result<(), String> {
        if self.left == 0 {
            return Err(format!("deep at {}", h.n));
        }
        self.left -= 1;
        if let Kind::Leaf(c) = h.kind() {
            self.out.push(*c)
        } else {
            self.out.push('(')
        }
        Ok(())
    }
    fn post(&mut self, h: &Hir) -> Result<(), String> {
        match h.kind() {
            Kind::Leaf(_) => {}
            Kind::Rep(r) => self.out += &format!("){{{}}}", r.max),
            _ => self.out.push(')'),
        }
        Ok(())
    }
    fn alt_in(&mut self) -> Result<(), String> {
        self.out.push('|');
        Ok(())
    }
}
struct Class {
    kind: ClassSet,
}
enum ClassSet {
    Item(Item),
    Op(Op),
}
enum Item {
    Lit(char),
    Bracketed(Box<Class>),
    Union(Vec<Item>),
}
struct Op {
    lhs: Box<ClassSet>,
    rhs: Box<ClassSet>,
}
struct Classes<'a> {
    stack: Vec<(Induct<'a>, CFrame<'a>)>,
}
enum Induct<'a> {
    Item(&'a Item),
    Op(&'a Op),
}
enum CFrame<'a> {
    Union {
        head: &'a Item,
        tail: &'a [Item],
    },
    Binary {
        op: &'a Op,
    },
    Lhs {
        op: &'a Op,
        lhs: &'a ClassSet,
        rhs: &'a ClassSet,
    },
}
fn induct<'a>(ast: &Induct<'a>) -> Option<CFrame<'a>> {
    match *ast {
        Induct::Item(&Item::Bracketed(ref x)) => match x.kind {
            ClassSet::Item(ref item) => Some(CFrame::Union {
                head: item,
                tail: &[],
            }),
            ClassSet::Op(ref op) => Some(CFrame::Binary { op }),
        },
        Induct::Item(&Item::Union(ref x)) => {
            if x.is_empty() {
                None
            } else {
                Some(CFrame::Union {
                    head: &x[0],
                    tail: &x[1..],
                })
            }
        }
        Induct::Op(op) => Some(CFrame::Lhs {
            op,
            lhs: &op.lhs,
            rhs: &op.rhs,
        }),
        _ => None,
    }
}
fn count(s: &ClassSet) -> usize {
    match s {
        ClassSet::Item(i) => shape(&Induct::Item(i)),
        ClassSet::Op(o) => shape(&Induct::Op(o)),
    }
}
fn shape(i: &Induct) -> usize {
    match induct(i) {
        None => 1,
        Some(CFrame::Union { head, tail }) => {
            10 + shape(&Induct::Item(head))
                + tail.iter().map(|t| shape(&Induct::Item(t))).sum::<usize>()
        }
        Some(CFrame::Binary { op }) => 100 + shape(&Induct::Op(op)),
        Some(CFrame::Lhs { op, lhs, rhs }) => 1000 + count(lhs) + count(rhs),
    }
}
pub fn run() -> String {
    let l = |c, n| Hir {
        kind: Kind::Leaf(c),
        n,
    };
    let t = Hir {
        n: 9,
        kind: Kind::Concat(vec![
            l('a', 1),
            Hir {
                n: 2,
                kind: Kind::Rep(Rep {
                    max: 3,
                    sub: Box::new(Hir {
                        n: 3,
                        kind: Kind::Alt(vec![
                            l('b', 4),
                            l('c', 5),
                            Hir {
                                n: 6,
                                kind: Kind::Concat(vec![]),
                            },
                        ]),
                    }),
                }),
            },
            l('d', 7),
        ]),
    };
    let c = Item::Bracketed(Box::new(Class {
        kind: ClassSet::Op(Op {
            lhs: Box::new(ClassSet::Item(Item::Union(vec![
                Item::Lit('a'),
                Item::Lit('b'),
            ]))),
            rhs: Box::new(ClassSet::Item(Item::Bracketed(Box::new(Class {
                kind: ClassSet::Item(Item::Lit('c')),
            })))),
        }),
    }));
    format!(
        "{:?} {:?} {}",
        visit(
            &t,
            Print {
                out: String::new(),
                left: 100
            }
        ),
        visit(
            &t,
            Print {
                out: String::new(),
                left: 4
            }
        ),
        shape(&Induct::Item(&c))
    )
}
