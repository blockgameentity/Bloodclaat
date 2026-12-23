struct Frame { px: [u32; 8] }

fn pairs(v: &mut [u32]) {
    for f in v.chunks_exact_mut(2) {
        let (l, r) = (f[0], f[1]);
        f[0] = r;
        f[1] += l;
    }
}

fn window(v: &mut [u32], at: usize) {
    let d = &mut v[at..at + 3];
    d[0] = 100;
    d[2] += 1;
}

fn grid(fr: &mut Frame, rows: &mut Vec<Vec<u32>>) {
    let top = &mut fr.px[4..];
    top[1] = 7;
    for (y, row) in rows.iter_mut().enumerate() {
        row[0] = y as u32 + 1;
    }
    for c in rows[0].chunks_mut(2) {
        c[0] *= 3;
    }
}

pub fn run() -> String {
    let mut v: Vec<u32> = (0..10).collect();
    pairs(&mut v);
    window(&mut v, 4);
    let mut fr = Frame { px: [0; 8] };
    let mut rows = vec![vec![1, 2, 3], vec![4, 5, 6]];
    grid(&mut fr, &mut rows);
    format!("{v:?} {:?} {rows:?}", fr.px)
}
