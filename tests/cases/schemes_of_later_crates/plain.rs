use api::{Info, Scheme, Sign, Told};

#[derive(Debug, Default)]
pub struct Plain;

impl Sign for Plain {
    fn sign(&self, text: &str) -> String {
        text.to_string()
    }
}

#[derive(Default)]
pub struct NoScheme {
    signer: Plain,
}

impl Scheme for NoScheme {
    fn id(&self) -> &str {
        "none"
    }
    fn signer(&self) -> &dyn Sign {
        &self.signer
    }
}

const EMPTY: Info = Info { code: None };

pub enum Failure {
    Service(Info),
    Timeout,
}

impl Told for Failure {
    fn info(&self) -> &Info {
        match self {
            Failure::Service(info) => info,
            Failure::Timeout => &EMPTY,
        }
    }
}
