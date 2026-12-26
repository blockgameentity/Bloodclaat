//! A field read by a function of the program: serde's derive writes a struct for it inside the visitor's
//! methods, whose own `deserialize` stands on the line of the outer one.
//@ gaps-in: memchr serde serde_core serde_json

mod flag {
    pub fn deserialize<'de, D: serde::Deserializer<'de>>(input: D) -> Result<bool, D::Error> {
        let raw: Option<u8> = serde::Deserialize::deserialize(input)?;
        Ok(raw.is_some_and(|n| n > 0))
    }
}

#[derive(Debug, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Query {
    #[serde(default, deserialize_with = "flag::deserialize")]
    include_expired: bool,
    #[serde(default)]
    limit: Option<i64>,
}

#[derive(Debug, Default, serde::Deserialize)]
struct Plain {
    #[serde(default)]
    limit: Option<i64>,
}

fn main() {
    for text in ["{}", r#"{"includeExpired": 1, "limit": 5}"#, r#"{"includeExpired": 0}"#, r#"{"includeExpired": "x"}"#] {
        match serde_json::from_slice::<Query>(text.as_bytes()) {
            Ok(q) => println!("{} {:?}", q.include_expired, q.limit),
            Err(e) => println!("refused: {e}"),
        }
    }
    println!("{:?}", serde_json::from_slice::<Plain>(br#"{"limit": 7}"#).map(|p| p.limit).ok());
}
