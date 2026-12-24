use std::collections::VecDeque;

#[derive(Debug)]
struct Ring {
    kept: VecDeque<u32>,
    names: VecDeque<(String, u8)>,
}

struct Wait {
    open: bool,
    queue: Option<u64>,
    work: Option<u64>,
}

fn split(ws: &[Wait]) -> (Vec<u64>, Vec<u64>) {
    let (mut q, mut w): (Vec<u64>, Vec<u64>) = ws.iter().filter(|w| !w.open).filter_map(|w| Some((w.queue?, w.work?))).unzip();
    q.sort_unstable();
    w.sort_unstable();
    (q, w)
}

fn main() {
    let ws = [
        Wait { open: false, queue: Some(4), work: Some(1) },
        Wait { open: true, queue: Some(9), work: Some(9) },
        Wait { open: false, queue: None, work: Some(7) },
        Wait { open: false, queue: Some(2), work: Some(3) },
    ];
    println!("{:?}", split(&ws));
    let (doubles, squares): (Vec<u32>, Vec<u32>) = (0..4).map(|k| (k * 2, k * k)).unzip();
    println!("{doubles:?} {squares:?}");
    let names = vec!["a".to_string(), "b".to_string()];
    let (x, y): (Vec<String>, Vec<usize>) = names.iter().map(|n| (n.clone(), n.len())).unzip();
    println!("{x:?} {y:?}");
    let mut r = Ring { kept: VecDeque::new(), names: VecDeque::new() };
    println!("{r:?}");
    r.kept.push_back(2);
    r.kept.push_front(1);
    r.names.push_back(("x".to_string(), 3));
    println!("{r:?} {:?}", r.kept);
    println!("{r:#?}");
}
