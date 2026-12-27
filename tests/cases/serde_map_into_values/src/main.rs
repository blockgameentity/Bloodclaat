//@ gaps-in: serde_core
//@ gaps-in: serde
// A `BTreeMap` turned into a deserializer, from which a map to an enum is read.
use serde::Deserialize;
use serde::de::IntoDeserializer;
use serde::de::value::Error;
use std::collections::BTreeMap;

#[derive(Deserialize, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Mode {
    Fast,
    Slow,
}

fn modes(all: BTreeMap<&str, &str>) -> Result<BTreeMap<String, Mode>, Error> {
    BTreeMap::deserialize(all.into_deserializer())
}

fn levels(all: BTreeMap<String, u8>) -> Result<BTreeMap<String, u32>, Error> {
    BTreeMap::deserialize(all.into_deserializer())
}

fn main() {
    println!("{:?}", modes(BTreeMap::from([("a", "slow"), ("b", "fast")])));
    println!("{}", modes(BTreeMap::from([("a", "none")])).unwrap_err());
    println!("{:?}", levels(BTreeMap::from([("low".to_string(), 1), ("high".to_string(), 9)])));
}
