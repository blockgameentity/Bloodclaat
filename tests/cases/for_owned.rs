struct Row { name: String }

fn get(n: u64) -> Result<String, String> {
    if n % 2 == 0 { Ok(n.to_string()) } else { Err(format!("odd {n}")) }
}

fn main() {
    for r in [get(2), get(3).map(|s| s + "!"), get(4)] {
        match r {
            Ok(v) => println!("ok {v}"),
            Err(e) => println!("err {e}"),
        }
    }
    let rows = [Row { name: "a".to_string() }, Row { name: "b".to_string() }];
    let mut kept = Vec::new();
    for mut row in vec![Row { name: "c".to_string() }] {
        row.name.push('?');
        kept.push(row);
    }
    for mut row in rows {
        row.name.push('!');
        kept.push(row);
    }
    for row in &kept {
        println!("{}", row.name);
    }
    let small = [1u64, 2, 3];
    for n in small {
        println!("{n}");
    }
    println!("{}", small.len());
    let held = [String::from("x"), String::from("y")];
    for s in held.iter() {
        println!("{s}");
    }
    for s in &held {
        println!("{s}");
    }
    for (i, s) in held.into_iter().enumerate() {
        println!("{i} {s}");
    }
}
