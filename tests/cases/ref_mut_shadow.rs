#[derive(Clone)]
struct Filter {
    hits: u32,
}

struct Finder {
    pre: Option<Filter>,
}

fn search(pre: &mut Option<Filter>) {
    if let Some(ref mut pre) = *pre {
        pre.hits += 1;
    }
}

pub fn run() -> String {
    let mut f = Finder { pre: Some(Filter { hits: 0 }) };
    search(&mut f.pre);
    let mut pre = f.pre.clone();
    if let Some(ref mut pre) = pre {
        pre.hits += 10;
    }
    match pre {
        Some(ref mut pre) => pre.hits += 100,
        None => {}
    }
    format!("{} {}", f.pre.unwrap().hits, pre.unwrap().hits)
}
