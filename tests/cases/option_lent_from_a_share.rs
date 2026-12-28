// `Option<&T>` of a field behind an `Arc`, as the account of AWS credentials, whose secret has a `Drop`.
use std::sync::Arc;

#[derive(Clone, PartialEq, Debug)]
struct AccountId {
    inner: String,
}

impl AccountId {
    fn as_str(&self) -> &str {
        &self.inner
    }
}

#[derive(Clone)]
struct Secret(String);

impl Drop for Secret {
    fn drop(&mut self) {
        println!("wiped {}", self.0.len());
    }
}

struct Inner {
    key: Secret,
    account_id: Option<AccountId>,
}

#[derive(Clone)]
struct Credentials(Arc<Inner>);

impl Credentials {
    fn account_id(&self) -> Option<&AccountId> {
        self.0.account_id.as_ref()
    }
}

fn main() {
    let c = Credentials(Arc::new(Inner { key: Secret("abc".into()), account_id: Some(AccountId { inner: "0123".into() }) }));
    let other = Credentials(Arc::new(Inner { key: Secret("de".into()), account_id: None }));
    let again = c.clone();
    println!("{:?} {:?} {}", again.account_id(), other.account_id(), c.0.key.0);
    drop(c);
    if let Some(a) = again.account_id() {
        println!("{}", a.as_str());
    }
    println!("{}", other.account_id().map(|a| a.as_str()).unwrap_or("none"));
}
