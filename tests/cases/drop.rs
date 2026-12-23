//! Where values end: the order `Drop` runs in, at every way out of a scope.
struct Noisy {
    name: &'static str,
    id: u32,
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {} {}", self.name, self.id);
    }
}

fn noisy(name: &'static str, id: u32) -> Noisy {
    Noisy { name, id }
}

struct Pair {
    left: Noisy,
    count: u32,
    right: Noisy,
}

struct Outer {
    pair: Pair,
    last: Noisy,
}

impl Drop for Outer {
    fn drop(&mut self) {
        println!("drop outer");
        self.last.id += 100;
    }
}

enum Held {
    One(Noisy),
    Two { a: Noisy, b: Noisy },
    Nothing,
}

fn scopes() {
    let _a = noisy("first", 1);
    let b = noisy("second", 2);
    {
        let _c = noisy("inner", 3);
        println!("in inner");
    }
    println!("leaving {}", b.id);
}

fn fields() {
    let _o = Outer { pair: Pair { left: noisy("left", 1), count: 2, right: noisy("right", 3) }, last: noisy("last", 4) };
    let p = Pair { left: noisy("pl", 5), count: 6, right: noisy("pr", 7) };
    println!("count {}", p.count);
}

fn early(n: u32) -> u32 {
    let a = noisy("early a", n);
    if n == 0 {
        println!("out early");
        return a.id + 10;
    }
    let b = noisy("early b", n);
    b.id + a.id
}

fn loops() {
    let _outer = noisy("outer", 0);
    let mut i = 0;
    loop {
        let _x = noisy("loop", i);
        i += 1;
        if i == 1 {
            continue;
        }
        let _y = noisy("loop y", i);
        if i == 3 {
            break;
        }
    }
    for k in 0..2 {
        let _z = noisy("for", k);
    }
    println!("loops done");
}

fn consume(n: Noisy) -> u32 {
    println!("consuming {}", n.id);
    n.id
}

fn keep(n: Noisy) -> Noisy {
    n
}

fn order(_a: Noisy, _b: Noisy) {
    let _c = noisy("local", 0);
    println!("body");
}

fn moves(flag: bool) {
    let a = noisy("moved", 1);
    let b = noisy("maybe", 2);
    let c = noisy("returned", 3);
    consume(a);
    if flag {
        consume(b);
    } else {
        println!("kept");
    }
    let d = keep(c);
    println!("end of moves {}", d.id);
}

fn assign() {
    let mut a = noisy("assign", 1);
    a = noisy("assign", a.id + 1);
    println!("assigned {}", a.id);
    let mut p = Pair { left: noisy("field", 1), count: 0, right: noisy("field", 2) };
    p.right = noisy("field", 3);
    p.count += 1;
    let mut q = noisy("again", 1);
    consume(q);
    q = noisy("again", 2);
    println!("done {} {}", p.count, q.id);
}

fn temporaries() {
    noisy("unused", 1);
    let _ = noisy("wild", 2);
    let kept = noisy("kept", 3);
    let _ = kept;
    println!("after temporaries");
}

fn shadow() {
    let x = noisy("shadow", 1);
    let x = noisy("shadow", x.id + 1);
    let y = x.id;
    let x = y * 10;
    println!("shadow {}", x);
}

fn mem_calls() {
    let a = noisy("dropped", 1);
    let b = noisy("forgotten", 2);
    let mut c = noisy("replaced", 3);
    std::mem::drop(a);
    std::mem::forget(b);
    let old = std::mem::replace(&mut c, noisy("replacement", 4));
    println!("old {}", old.id);
    drop(noisy("direct", 5));
    let mut o = Some(noisy("taken", 6));
    let t = o.take();
    println!("took {}", t.is_some());
    let mut v = vec![noisy("vec take", 7)];
    let w = std::mem::take(&mut v);
    println!("lens {} {}", v.len(), w.len());
}

fn containers() {
    let mut v = Vec::new();
    v.push(noisy("vec", 1));
    v.push(noisy("vec", 2));
    let _o = Some(noisy("option", 3));
    let _n: Option<Noisy> = None;
    let _t = (noisy("tuple", 4), 5, noisy("tuple", 6));
    let _a = [noisy("array", 7), noisy("array", 8)];
    let _b = Box::new(noisy("boxed", 9));
    let mut w = vec![noisy("cleared", 10)];
    w.clear();
    println!("len {} {}", v.len(), w.len());
}

fn enums() {
    let _a = Held::One(noisy("one", 1));
    let b = Held::Two { a: noisy("two a", 2), b: noisy("two b", 3) };
    let _c = Held::Nothing;
    match b {
        Held::Two { ref a, .. } => println!("two {}", a.id),
        _ => println!("other"),
    }
    match Some(noisy("matched", 4)) {
        Some(n) => println!("matched {}", n.id),
        None => println!("none"),
    }
    let mut stack = vec![noisy("popped", 5), noisy("popped", 6)];
    while let Some(n) = stack.pop() {
        println!("pop {}", n.id);
    }
    if let Some(n) = stack.pop() {
        println!("never {}", n.id);
    }
    println!("end of enums");
}

fn tail_value() -> u32 {
    let a = noisy("tail", 1);
    let v = {
        let b = noisy("tail inner", 2);
        a.id + b.id
    };
    println!("sum {v}");
    v + a.id
}

pub fn run() -> String {
    scopes();
    fields();
    let a = early(0);
    let b = early(1);
    loops();
    order(noisy("param", 1), noisy("param", 2));
    moves(true);
    moves(false);
    assign();
    temporaries();
    shadow();
    mem_calls();
    containers();
    enums();
    let c = tail_value();
    format!("{a} {b} {c}\n")
}
