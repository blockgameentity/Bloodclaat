//@ gaps-in: serde_core
// A text turned into a deserializer by `IntoDeserializer for &str`, from which an enum is read, and bytes
// from which a text is, each with serde's error and with one of the program's.
use serde::de::IntoDeserializer;
use serde::{Deserialize, de};
use std::fmt;

#[derive(Deserialize, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Mode {
    Fast,
    Slow,
}

#[derive(Debug)]
struct Refused(String);

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "refused: {}", self.0)
    }
}

impl std::error::Error for Refused {}

impl de::Error for Refused {
    fn custom<T: fmt::Display>(said: T) -> Self {
        Refused(said.to_string())
    }
}

fn mode(text: &str) -> Result<Mode, de::value::Error> {
    Mode::deserialize(text.into_deserializer())
}

fn own_mode(text: &str) -> Result<Mode, Refused> {
    Mode::deserialize(text.into_deserializer())
}

fn name(bytes: &[u8]) -> Result<String, Refused> {
    String::deserialize(bytes.into_deserializer())
}

fn main() {
    println!("{:?} {:?}", mode("fast"), mode("slow"));
    println!("{:?} {:?}", own_mode("fast").is_ok(), own_mode("slow").is_ok());
    match mode("other") {
        Ok(found) => println!("found {found:?}"),
        Err(e) => println!("{e}"),
    }
    match own_mode("other") {
        Ok(found) => println!("found {found:?}"),
        Err(e) => println!("{e}"),
    }
    println!("{:?}", name(b"bytes").ok());
    match name(&[0xff, 0x61]) {
        Ok(found) => println!("found {found:?}"),
        Err(e) => println!("{e}"),
    }
}
