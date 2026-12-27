//@ gaps-in: serde_core
//@ gaps-in: serde
// A `Vec` turned into a deserializer, from which a list and a list of enums are read.
use serde::Deserialize;
use serde::de::IntoDeserializer;
use serde::de::value::Error;

#[derive(Deserialize, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Mode {
    Fast,
    Slow,
}

fn numbers(all: Vec<u32>) -> Result<Vec<u32>, Error> {
    Vec::deserialize(all.into_deserializer())
}

fn modes(all: Vec<&str>) -> Result<Vec<Mode>, Error> {
    Vec::deserialize(all.into_deserializer())
}

fn main() {
    println!("{:?}", numbers(vec![1, 2, 3]));
    println!("{:?}", modes(vec!["slow", "fast"]));
    println!("{}", modes(vec!["slow", "none"]).unwrap_err());
}
