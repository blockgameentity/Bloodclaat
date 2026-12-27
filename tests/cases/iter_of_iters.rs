//! A function that answers an iterator whose items hold an iterator themselves.

use std::collections::BTreeMap;

struct Endpoint {
    headers: BTreeMap<String, Vec<String>>,
    sizes: Vec<(u32, Vec<u32>)>,
}

impl Endpoint {
    fn headers(&self) -> impl Iterator<Item = (&str, impl Iterator<Item = &str>)> {
        self.headers.iter().map(|(k, v)| (k.as_ref(), v.iter().map(|v| v.as_ref())))
    }

    fn doubled(&self) -> impl Iterator<Item = (u32, impl Iterator<Item = u32>)> {
        self.sizes.iter().map(|(n, all)| (*n, all.iter().map(|x| x.wrapping_mul(2))))
    }
}

fn listed(endpoint: &Endpoint) -> Vec<String> {
    let mut out = Vec::new();
    for (name, values) in endpoint.headers() {
        out.push(format!("[{name}]"));
        for value in values {
            if value.is_empty() {
                break;
            }
            out.push(value.to_owned());
        }
    }
    out
}

fn main() {
    let mut headers = BTreeMap::new();
    headers.insert("accept".to_string(), vec!["a".to_string(), "b".to_string()]);
    headers.insert("empty".to_string(), vec![]);
    headers.insert("host".to_string(), vec!["h".to_string(), String::new(), "never".to_string()]);
    let endpoint = Endpoint { headers, sizes: vec![(1, vec![1, 2, 3]), (2, vec![])] };
    println!("{:?}", listed(&endpoint));
    for (n, all) in endpoint.doubled() {
        println!("{n} {}", all.sum::<u32>());
    }
}
