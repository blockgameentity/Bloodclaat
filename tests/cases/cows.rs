use std::borrow::Cow;

struct Held<'a> { bytes: Cow<'a, [u8]>, text: Cow<'a, str> }

fn wrap<'a>(v: Vec<u8>, t: &'a str) -> Held<'a> {
    Held { bytes: v.into(), text: t.into() }
}

fn lend(v: &[u8]) -> Cow<'_, [u8]> { v.into() }
fn lend_vec(v: &Vec<u8>) -> Cow<'_, [u8]> { Cow::from(v) }
fn owned(s: String) -> Cow<'static, str> { s.into() }
fn pieces() -> Vec<Cow<'static, [u8]>> {
    let a = [vec![1u8, 2].into(), vec![3u8].into()];
    a.to_vec()
}

pub fn run() -> String {
    let h = wrap(vec![7, 8], "hi");
    let v = vec![4u8, 5];
    let a = lend(&v);
    let b = lend_vec(&v);
    let o = owned(String::from("own"));
    format!("{:?} {} {:?} {:?} {o} {} {} {}", h.bytes, h.text, a, b, pieces().len(), pieces()[0][1], h.bytes.len())
}
