use api::{code_of, Info, Scheme, Shared, Sign, Told};
use plain::{Failure, FakeScheme, NoScheme};

#[derive(Debug)]
struct Keyed {
    key: String,
}

impl Sign for Keyed {
    fn sign(&self, text: &str) -> String {
        format!("{text}+{}", self.key)
    }
}

struct KeyScheme {
    signer: Keyed,
}

impl Scheme for KeyScheme {
    fn id(&self) -> &str {
        "key"
    }
    fn signer(&self) -> &dyn Sign {
        &self.signer
    }
}

struct Holder {
    info: Info,
}

impl Told for Holder {
    fn info(&self) -> &Info {
        &self.info
    }
}

fn main() {
    let all = [
        Shared::new(NoScheme::default()),
        Shared::new(KeyScheme { signer: Keyed { key: "k".to_string() } }),
    ];
    for s in &all {
        let signer = s.signer();
        println!("{} {} {:?}", s.id(), signer.sign("a"), signer);
    }
    println!("{}", Shared::new(FakeScheme).id());
    let service = Failure::Service(Info { code: Some("denied".to_string()) });
    let holder = Holder { info: Info { code: Some("held".to_string()) } };
    println!("{} {} {}", code_of(&service), code_of(&Failure::Timeout), code_of(&holder));
    println!("{:?} {}", Failure::Timeout.info(), service.info() == holder.info());
}
