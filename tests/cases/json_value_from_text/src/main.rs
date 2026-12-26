//! A `serde_json::Value` read from text with `preserve_order` and `raw_value`, as `sqlx` turns on: nested, with escapes, and what is refused.
//@ gaps-in: serde_json
//@ gaps-in: serde_core
//@ gaps-in: indexmap
//@ gaps-in: hashbrown
//@ gaps-in: equivalent
//@ gaps-in: foldhash
//@ gaps-in: memchr
//@ gaps-in: itoa
//@ gaps-in: zmij
use serde_json::Value;

fn main() {
    for text in [
        r#"{"z":[1,-2,{"b":null,"a":true}],"a":"\u00e9\ud83d\ude00\n","n":18446744073709551615}"#,
        " [ ] ",
        r#""plain""#,
        "{}",
        "null",
        r#"{"a":1,"b":2,"a":3}"#,
        r#"{"a":1,}"#,
        "[1 2]",
        r#"{"a" 1}"#,
        "",
        "[1] x",
    ] {
        match text.parse::<Value>() {
            Ok(v) => println!("{v} {}", v.is_object()),
            Err(e) => println!("{e}"),
        }
    }
}
