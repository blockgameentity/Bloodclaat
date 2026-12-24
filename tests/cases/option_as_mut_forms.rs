fn pair(cur: &mut Option<(u32, u32)>) {
    for i in 0..3 {
        let Some((class, anon)) = cur.as_mut() else {
            continue;
        };
        *class += i;
        *anon += 1;
    }
}

fn parts(text: &str) -> (Option<u32>, String) {
    let mut parts = text.strip_prefix("v:").map(|s| s.split(':'));
    let mip = parts.as_mut().and_then(|p| p.next()).and_then(|m| m.parse::<u32>().ok());
    let plane = parts.as_mut().and_then(|p| p.next()).unwrap_or("Default");
    (mip, plane.to_string())
}

fn attach(q: Option<&mut Vec<u32>>) {
    if let Some(q) = q {
        q.push(9);
    }
}

fn main() {
    let mut p = Some((1, 2));
    pair(&mut p);
    println!("{p:?}");
    println!("{:?} {:?} {:?}", parts("v:3:x"), parts("v:7"), parts("w"));
    let mut q = Some(vec![]);
    attach(q.as_mut());
    attach(q.as_mut());
    attach(None);
    println!("{q:?}");
}
