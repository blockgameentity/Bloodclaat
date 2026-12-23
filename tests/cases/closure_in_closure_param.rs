fn apply<F: FnOnce(String) -> String>(x: String, f: F) -> String {
    f(x)
}

fn main() {
    let tag = String::from("t");
    let out = apply(String::from("a"), |a| apply(a, |s| s + "!"));
    let kept = apply(tag.clone(), move |b| apply(b, |s| s + &tag));
    println!("{out} {kept}");
}
