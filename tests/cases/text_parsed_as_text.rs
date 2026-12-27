//! `s.parse::<String>()`, which never fails, opened where nothing else says its type, as aws-sdk-s3's
//! `load_config(..).map(|it| it.parse().unwrap())`.
use std::collections::HashMap;

struct Config {
    values: HashMap<&'static str, String>,
    endpoint: Option<String>,
}

impl Config {
    fn load(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(|s| s.as_str())
    }
}

struct Builder {
    endpoint: Option<String>,
}

impl Builder {
    fn set_endpoint(&mut self, endpoint: Option<String>) -> &mut Self {
        self.endpoint = endpoint;
        self
    }
}

fn from_config(config: &Config, key: Option<&str>) -> Builder {
    let mut builder = Builder { endpoint: None };
    builder.set_endpoint(
        key.and_then(|key| config.load(key).map(|it| it.parse().unwrap()))
            .or_else(|| config.endpoint.as_ref().map(|s| s.to_string())),
    );
    builder
}

fn main() {
    let mut values = HashMap::new();
    values.insert("url", "http://here".to_string());
    let config = Config { values, endpoint: Some("http://there".to_string()) };
    for key in [Some("url"), Some("uri"), None] {
        println!("{:?}", from_config(&config, key).endpoint);
    }
    let text: String = "plain".parse().unwrap();
    println!("{text}");
    println!("{:?}", "whole".parse::<String>());
}
