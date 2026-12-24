use args::{Answer, Arg, Name};

fn main() {
    let a = Arg::new().name("file").id("four");
    let b = Arg::new().name(None::<&str>).id(Some("ab"));
    let c = Arg::new().name(Answer::Value(Name::from("given"))).id(Some("abc"));
    println!("{} {} {} {} {} {}", a.name, a.id, b.name, b.id, c.name, c.id);
}
