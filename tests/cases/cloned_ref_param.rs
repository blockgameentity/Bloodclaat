//! `cloned` of an `Option<&T>` that a function takes, where the copy is kept.
#[derive(Clone)]
struct Surface {
    id: u32,
    name: String,
}

struct Request {
    surface: Option<Surface>,
}

fn request(surface: Option<&Surface>) -> Request {
    Request { surface: surface.cloned() }
}

fn main() {
    let s = Surface { id: 7, name: String::from("top") };
    let mut made = request(Some(&s));
    if let Some(kept) = made.surface.as_mut() {
        kept.id += 1;
        kept.name.push('!');
    }
    let kept = made.surface.unwrap();
    println!("{} {} {} {} {}", s.id, s.name, kept.id, kept.name, request(None).surface.is_none());
}
