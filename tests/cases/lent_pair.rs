//! Two optional parts of a value, matched together and lent together, as the client and the settings
//! of a provider that may not be there.

use std::sync::Arc;

struct Oidc {
    issuer: String,
    scopes: Vec<String>,
}

struct State {
    client: Option<Arc<String>>,
    config: Arc<Config>,
}

struct Config {
    oidc: Option<Oidc>,
}

impl State {
    fn require(&self) -> Result<(&Arc<String>, &Oidc), String> {
        match (&self.client, self.config.oidc.as_ref()) {
            (Some(client), Some(oidc)) => Ok((client, oidc)),
            _ => Err("not configured".to_string()),
        }
    }

    fn both(&self) -> Option<(&Arc<String>, &Oidc)> {
        if let (Some(client), Some(oidc)) = (&self.client, &self.config.oidc) {
            Some((client, oidc))
        } else {
            None
        }
    }
}

fn state(client: bool, oidc: bool) -> State {
    State {
        client: client.then(|| Arc::new("client".to_string())),
        config: Arc::new(Config {
            oidc: oidc.then(|| Oidc { issuer: "issuer".to_string(), scopes: vec!["a".to_string(), "b".to_string()] }),
        }),
    }
}

fn main() {
    for (client, oidc) in [(true, true), (true, false), (false, true), (false, false)] {
        let state = state(client, oidc);
        println!("{} {}", state.require().is_ok(), state.both().is_some());
        match state.require() {
            Ok((client, oidc)) => println!("{client} {} {}", oidc.issuer, oidc.scopes.len()),
            Err(why) => println!("{why}"),
        }
        if let Some((client, oidc)) = state.both() {
            println!("{} {}", client.len(), oidc.scopes.join(","));
        }
    }
}
