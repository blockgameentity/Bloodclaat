// `.find(..).map(|bytes| Name::from(bytes.clone()))` over a list of lists: the copy of what was found is a list of its
// own, as rustls makes the protocol it chose.
#[derive(Debug, PartialEq)]
struct Name(Vec<u8>);

impl From<Vec<u8>> for Name {
    fn from(bytes: Vec<u8>) -> Self {
        Name(bytes)
    }
}

impl AsRef<[u8]> for Name {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}

struct Config {
    ours: Vec<Vec<u8>>,
}

struct Common {
    chosen: Option<Name>,
}

fn choose(config: &Config, common: &mut Common, theirs: &[Name]) {
    let ours = &config.ours;
    common.chosen = ours
        .iter()
        .find(|o| theirs.iter().any(|t| t.as_ref() == o.as_slice()))
        .map(|bytes| Name::from(bytes.clone()));
}

fn main() {
    let config = Config { ours: vec![b"h2".to_vec(), b"http/1.1".to_vec()] };
    let mut common = Common { chosen: None };
    choose(&config, &mut common, &[Name(b"spdy".to_vec()), Name(b"http/1.1".to_vec())]);
    if let Some(name) = common.chosen.as_mut() {
        name.0.push(b'!');
    }
    println!("{:?} {:?}", common.chosen, config.ours);
    choose(&config, &mut common, &[Name(b"spdy".to_vec())]);
    println!("{:?}", common.chosen);
}
