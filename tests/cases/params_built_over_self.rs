// Parameters that borrow from `self`, made by a builder over the type of their settings, as those of an AWS message signer.
#[derive(Debug, Clone)]
struct Identity {
    key: String,
}

#[derive(Debug)]
struct Missing {
    what: &'static str,
}

impl Missing {
    fn new(what: &'static str) -> Self {
        Missing { what }
    }
}

impl From<Missing> for String {
    fn from(m: Missing) -> String {
        format!("{} is required", m.what)
    }
}

#[derive(Debug, Clone)]
struct Name(String);

impl AsRef<str> for Name {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

#[derive(Debug)]
struct Params<'a, S> {
    identity: &'a Identity,
    name: &'a str,
    time: u64,
    settings: S,
}

#[derive(Debug)]
struct Builder<'a, S> {
    identity: Option<&'a Identity>,
    name: Option<&'a str>,
    time: Option<u64>,
    settings: Option<S>,
}

impl<S> Default for Builder<'_, S> {
    fn default() -> Self {
        Builder { identity: None, name: None, time: None, settings: None }
    }
}

impl<S> Params<'_, S> {
    fn builder<'a>() -> Builder<'a, S> {
        Default::default()
    }
}

impl<'a, S> Builder<'a, S> {
    fn identity(mut self, identity: &'a Identity) -> Self {
        self.identity = Some(identity);
        self
    }
    fn name(mut self, name: &'a str) -> Self {
        self.name = Some(name);
        self
    }
    fn time(mut self, time: u64) -> Self {
        self.time = Some(time);
        self
    }
    fn settings(mut self, settings: S) -> Self {
        self.settings = Some(settings);
        self
    }
    fn checked(self) -> Result<Params<'a, S>, Missing> {
        Ok(Params {
            identity: self.identity.ok_or_else(|| Missing::new("identity"))?,
            name: self.name.ok_or_else(|| Missing::new("name"))?,
            time: self.time.ok_or_else(|| Missing::new("time"))?,
            settings: self.settings.ok_or_else(|| Missing::new("settings"))?,
        })
    }
    fn converted(self) -> Result<Params<'a, S>, String> {
        Ok(Params { identity: self.identity.ok_or(Missing { what: "who" })?, name: "none", time: 0, settings: self.settings.ok_or("no settings")? })
    }
    fn build(self) -> Result<Params<'a, S>, String> {
        Ok(Params {
            identity: self.identity.ok_or("no identity")?,
            name: self.name.ok_or("no name")?,
            time: self.time.ok_or("no time")?,
            settings: self.settings.ok_or("no settings")?,
        })
    }
}

struct Signer<S> {
    last: String,
    identity: Identity,
    name: Name,
    settings: S,
}

impl<S> Signer<S>
where
    S: Clone + Default + std::fmt::Debug,
{
    fn params(&self) -> Params<'_, S> {
        let builder = Params::builder().identity(&self.identity).name(self.name.as_ref()).time(7).settings(self.settings.clone());
        builder.build().unwrap()
    }
    fn checked(&self) -> Params<'_, S> {
        Params::builder().identity(&self.identity).name("n").time(1).settings(self.settings.clone()).checked().unwrap()
    }
    fn converted(&self) -> Params<'_, S> {
        Params::builder().identity(&self.identity).settings(self.settings.clone()).converted().unwrap()
    }
}

impl Signer<Vec<u8>> {
    fn sign(&mut self, text: &str) -> String {
        let p = self.params();
        let signed = format!("{}/{}/{}/{:?}/{}/{text}", p.identity.key, p.name, p.time, p.settings, self.last);
        self.last = text.to_string();
        signed
    }
}

fn main() {
    let mut s = Signer { last: String::new(), identity: Identity { key: "k".into() }, name: Name("s3".into()), settings: vec![1u8, 2] };
    println!("{}", s.sign("a"));
    println!("{}", s.sign("b"));
    println!("{:?}", s.params());
    println!("{:?} {:?}", s.checked(), s.converted());
    println!("{:?}", Params::<u8>::builder().name("n").checked().map(|p| p.time));
    println!("{:?}", Params::<u8>::builder().converted().map(|p| p.time));
    println!("{:?}", Params::<u8>::builder().build().map(|p| p.time));
}
