use std::borrow::Cow;

pub struct Info<'a> {
    clear: Option<Cow<'a, [u8]>>,
}

fn marks(input: &[u8], info: &Info) -> Vec<u8> {
    let clear = info.clear.as_deref();
    let mut out = vec![0; input.len() / 2];
    for (two, o) in input.chunks_exact(2).zip(out.iter_mut()) {
        *o = if Some(two) == clear { 0 } else { 0xFF };
    }
    out
}

fn first(input: &[u8], info: &Info) -> Vec<u8> {
    let clear = info.clear.as_deref();
    input
        .iter()
        .map(|x| {
            if let Some(clear) = clear {
                if *x == clear[0] { 1 } else { 2 }
            } else {
                3
            }
        })
        .collect()
}

fn own(info: &Info) -> bool {
    match &info.clear {
        Some(c) => matches!(c, Cow::Owned(_)),
        None => false,
    }
}

pub fn run() -> String {
    let data = [1u8, 2, 3, 4, 1, 2];
    let a = Info { clear: Some(Cow::Borrowed(&data[..2])) };
    let b = Info { clear: Some(Cow::Owned(vec![3, 4])) };
    let c = Info { clear: None };
    let mut out = String::new();
    for i in [&a, &b, &c] {
        out.push_str(&format!("{:?} {:?} {} ", marks(&data, i), first(&data, i), own(i)));
    }
    out
}
