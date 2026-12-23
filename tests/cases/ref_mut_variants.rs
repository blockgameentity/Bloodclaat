enum Dyn { Cull(u32), Bind { buffers: Vec<(u64, u64)> } }

enum Rec {
    Push { buffer: u64, offset: u64, n: u32 },
    Index { buffer: u64, offset: u64 },
    Count { buffer: u64, offset: u64, count: u64 },
    Vertex { buffers: Vec<(u64, u64)> },
    Dynamic(Dyn),
    End,
}

fn alternatives(rec: &mut Rec, f: &mut dyn FnMut(&mut u64, &mut u64)) {
    match rec {
        Rec::Push { buffer, offset, .. } | Rec::Index { buffer, offset } => f(buffer, offset),
        Rec::Count { buffer, offset, count } => {
            f(buffer, offset);
            f(count, offset);
        }
        _ => {}
    }
}

fn lists(rec: &mut Rec) {
    match rec {
        Rec::Vertex { buffers, .. } => buffers.iter_mut().for_each(|(b, o)| {
            *b += 1;
            *o += 2;
        }),
        Rec::Dynamic(Dyn::Bind { buffers, .. }) => {
            buffers.iter_mut().for_each(|b| b.0 += 100);
        }
        _ => {}
    }
}

fn show(r: &Rec) -> String {
    match r {
        Rec::Push { buffer, offset, n } => format!("p{buffer},{offset},{n}"),
        Rec::Index { buffer, offset } => format!("i{buffer},{offset}"),
        Rec::Count { buffer, offset, count } => format!("c{buffer},{offset},{count}"),
        Rec::Vertex { buffers } => format!("v{buffers:?}"),
        Rec::Dynamic(Dyn::Bind { buffers }) => format!("d{buffers:?}"),
        Rec::Dynamic(Dyn::Cull(c)) => format!("u{c}"),
        Rec::End => "e".to_string(),
    }
}

pub fn run() -> String {
    let mut all = vec![
        Rec::Push { buffer: 1, offset: 2, n: 3 },
        Rec::Index { buffer: 4, offset: 5 },
        Rec::Count { buffer: 6, offset: 7, count: 8 },
        Rec::Vertex { buffers: vec![(1, 1)] },
        Rec::Dynamic(Dyn::Bind { buffers: vec![(2, 2)] }),
        Rec::Dynamic(Dyn::Cull(9)),
        Rec::End,
    ];
    let mut calls = 0;
    for r in &mut all {
        alternatives(r, &mut |a, b| {
            calls += 1;
            *a += 10;
            *b += 20;
        });
        lists(r);
    }
    let shown: Vec<String> = all.iter().map(show).collect();
    format!("{calls} {}", shown.join(" "))
}
