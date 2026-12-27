// A setter that takes whatever can be tried into the field's type, with the error of that conversion.
use std::fmt;

#[derive(Debug, Clone)]
enum Parsed {
    Short(u16),
    Long(String),
}

#[derive(Debug, Clone)]
struct Address {
    text: String,
    parsed: Parsed,
}

#[derive(Debug)]
struct Bad {
    why: &'static str,
}

impl fmt::Display for Bad {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "bad address: {}", self.why)
    }
}

impl std::error::Error for Bad {}

fn parse(text: &str) -> Result<Parsed, Bad> {
    if text.is_empty() {
        return Err(Bad { why: "empty" });
    }
    match text.parse::<u16>() {
        Ok(n) => Ok(Parsed::Short(n)),
        Err(_) => Ok(Parsed::Long(text.to_uppercase())),
    }
}

impl TryFrom<String> for Address {
    type Error = Bad;
    fn try_from(value: String) -> Result<Self, Self::Error> {
        let parsed = parse(&value)?;
        Ok(Address { text: value, parsed })
    }
}

impl<'a> TryFrom<&'a str> for Address {
    type Error = Bad;
    fn try_from(value: &'a str) -> Result<Self, Self::Error> {
        Self::try_from(value.to_string())
    }
}

impl From<u16> for Address {
    fn from(n: u16) -> Self {
        Address { text: n.to_string(), parsed: Parsed::Short(n) }
    }
}

#[derive(Debug)]
struct Request<B> {
    body: B,
    address: Address,
}

impl<B> Request<B> {
    fn new(body: B) -> Self {
        Request { body, address: Address::from(0) }
    }

    fn set_address<U>(&mut self, address: U) -> Result<(), U::Error>
    where
        U: TryInto<Address>,
    {
        let address = address.try_into()?;
        self.address = address;
        Ok(())
    }

    fn address(&self) -> &str {
        &self.address.text
    }
}

impl Request<Vec<u8>> {
    fn get(address: impl AsRef<str>) -> Result<Self, Bad> {
        let mut request = Self::new(Vec::new());
        request.set_address(address.as_ref())?;
        Ok(request)
    }
}

fn send(to: &str) -> Result<String, Box<dyn std::error::Error>> {
    let mut request = Request::new("body");
    request.set_address(to)?;
    Ok(format!("{} {:?}", request.address(), request.address.parsed))
}

fn main() {
    let mut request = Request::new(7u8);
    println!("{:?}", request.set_address("here").is_ok());
    println!("{} {:?} {}", request.address(), request.address.parsed, request.body);
    println!("{:?}", request.set_address(String::from("81")).is_ok());
    println!("{} {:?}", request.address(), request.address.parsed);
    // What cannot be read leaves the old one.
    match request.set_address("") {
        Ok(()) => println!("set"),
        Err(e) => println!("{e}, still {}", request.address()),
    }
    let whole = request.address.clone();
    let mut other = Request::new("text");
    other.set_address(whole).unwrap();
    other.set_address(9u16).unwrap();
    println!("{:?}", other);
    println!("{:?}", Request::get("there").map(|r| r.address.text));
    println!("{:?}", Request::get("").map(|r| r.address.text));
    println!("{:?} {}", send("5").unwrap(), send("").unwrap_err());
}
