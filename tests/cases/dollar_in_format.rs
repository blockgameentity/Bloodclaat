fn main() {
    let name = "box";
    let v = 3;
    println!("$name ${v} $$ $(id) {name} a${{v}}");
    println!("${{HOME:-/x}} {} $", v);
    let s = format!("export A=\"$name\" B=${v} {v}$");
    println!("{s}");
    eprintln!("cost: $v");
    print!("$v{}", "$v");
    println!();
}
