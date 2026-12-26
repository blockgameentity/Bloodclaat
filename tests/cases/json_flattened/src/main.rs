//@ gaps-in: memchr
//@ gaps-in: serde
//@ gaps-in: serde_core
//@ gaps-in: serde_json
//@ gaps-in: itoa
//@ gaps-in: zmij
//! `#[serde(flatten)]` through serde and serde_json: the fields of one struct written among those of another, and read
//! back out of them.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
struct Report {
    cores: u32,
    limit: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
struct Seen {
    #[serde(flatten)]
    report: Report,
    age: u64,
}

fn main() {
    let seen = Seen { report: Report { cores: 8, limit: 6.5 }, age: 3 };
    println!("{}", serde_json::to_string(&seen).unwrap());
    let texts = [
        r#"{"cores":8,"limit":6.5,"age":3}"#,
        r#"{"age":1,"other":[1,{"a":null}],"limit":2,"cores":4}"#,
        r#"{"cores":8,"age":3}"#,
        r#"{"cores":"x","limit":1,"age":3}"#,
        r#"{"cores":8,"limit":6.5}"#,
        r#"{"cores":8,"cores":9,"limit":6.5,"age":3}"#,
        r#"[]"#,
    ];
    for text in texts {
        match serde_json::from_slice::<Seen>(text.as_bytes()) {
            Ok(seen) => println!("{seen:?}"),
            Err(e) => println!("{e}"),
        }
    }
}
