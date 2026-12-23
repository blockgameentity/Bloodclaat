//! Closures and function items passed around: to `Option` and `Result`, to iterators,
//! to the crate's own functions and through function pointers.
#[derive(Clone, Copy)]
pub enum Tag {
    Number(u64),
    Nothing,
}

pub struct Wrapped(pub u64);

pub struct Op {
    pub name: &'static str,
    pub run: fn(u64) -> u64,
}

fn double(x: u64) -> u64 {
    x.wrapping_mul(2)
}

fn large(x: &u64) -> bool {
    *x > 3
}

fn bump(x: &mut u64) {
    *x += 1;
}

fn pick(n: u64) -> fn(u64) -> u64 {
    if n == 0 { double } else { |x| x + 100 }
}

fn apply(f: impl Fn(u64) -> u64, x: u64) -> u64 {
    f(x)
}

fn twice<F: Fn(u64) -> u64>(f: F, x: u64) -> u64 {
    f(f(x))
}

fn each<F>(mut f: F)
where
    F: FnMut(u64),
{
    f(1);
    f(2);
    f(3);
}

fn through(f: &dyn Fn(u64) -> u64, x: u64) -> u64 {
    apply(f, x) + twice(f, x)
}

fn tag(t: Tag) -> u64 {
    match t {
        Tag::Number(n) => n,
        Tag::Nothing => 999,
    }
}

fn options(out: &mut String, o: Option<u64>) {
    let k = 3u64;
    let added = o.map(|x| x + k);
    let doubled = o.map(double);
    let tagged = o.map(Tag::Number);
    let wrapped = o.map(Wrapped);
    let chained = o.and_then(|x| if x > 2 { Some(x) } else { None }).map(double);
    let other = o.or_else(|| Some(77));
    let filled = o.unwrap_or_else(|| k * 11);
    let either = o.map_or(5, |x| x + 1);
    let lazy = o.map_or_else(|| 6, double);
    let kept = o.filter(|x| *x % 2 == 0);
    let big = o.is_some_and(|x| x > 3);
    let result = o.ok_or_else(|| k + 1);
    out.push_str(&format!(
        "{} {} {} {} {}\n",
        added.unwrap_or(0),
        doubled.unwrap_or(0),
        tag(tagged.unwrap_or(Tag::Nothing)),
        match wrapped {
            Some(w) => w.0,
            None => 0,
        },
        chained.unwrap_or(0),
    ));
    out.push_str(&format!("{} {} {} {} {} {}\n", other.unwrap_or(0), filled, either, lazy, kept.unwrap_or(0), big));
    let shown = match result {
        Ok(x) => x,
        Err(e) => e * 1000,
    };
    out.push_str(&format!("{}\n", shown));
}

fn results(out: &mut String, r: Result<u64, u64>) {
    let k = 10u64;
    let a = r.map(|x| x + k).map_err(|e| e * k);
    let b = a.and_then(|x| if x > 11 { Ok(x) } else { Err(x + 1) });
    let c = b.unwrap_or_else(|e| e + 500);
    let d = r.map_or(0, |x| x + 1);
    let e = r.is_err_and(|e| e > 1);
    out.push_str(&format!("{} {} {}\n", c, d, e));
}

fn early(out: &mut String, o: Option<u64>) {
    let checked = o.map(|x| {
        if x == 4 {
            return 40;
        }
        x
    });
    out.push_str(&format!("{}\n", checked.unwrap_or(0)));
}

pub fn run() -> String {
    let mut out = String::new();
    for o in [None, Some(1), Some(4), Some(5)] {
        options(&mut out, o);
        early(&mut out, o);
    }
    results(&mut out, Ok(1));
    results(&mut out, Ok(5));
    results(&mut out, Err(2));

    let v: Vec<u64> = vec![1, 2, 3, 4, 5];
    let w: Vec<u64> = v.iter().copied().map(double).filter(large).collect();
    for x in w {
        out.push_str(&format!("{} ", x));
    }
    out.push_str(&format!("{} {}\n", v.iter().any(large), v.iter().all(large)));

    let mut total = 0u64;
    let step = 7u64;
    each(|x| total = total * 10 + x + step);
    out.push_str(&format!("{}\n", total));
    let mut seen: Vec<u64> = Vec::new();
    each(|x| seen.push(x * step));
    out.push_str(&format!("{} {}\n", seen.len(), seen[2]));

    let offset = 9u64;
    let add = |x: u64| x + offset;
    out.push_str(&format!("{} {} {}\n", apply(add, 1), twice(double, 3), through(&|x| x + offset, 1)));
    out.push_str(&format!("{} {}\n", apply(double, 8), apply(|x| x + total, 0)));

    let ops = vec![Op { name: "double", run: double }, Op { name: "hundred", run: pick(1) }, Op { name: "square", run: |x| x * x }];
    for op in &ops {
        let f = op.run;
        out.push_str(&format!("{} {} {} {}\n", op.name, f(6), (op.run)(7), apply(f, 8)));
    }
    let g: fn(&mut u64) = bump;
    let mut n = 1u64;
    g(&mut n);
    let h = double;
    out.push_str(&format!("{} {}\n", n, h(n)));
    out.push_str(&format!("{}\n", (|a: u64, b: u64| a * 10 + b)(offset, step)));
    out
}
