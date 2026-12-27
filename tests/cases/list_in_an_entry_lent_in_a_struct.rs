// A list two layers down in an entry of a map, picked by a `match` whose other arms leave: what is found in it is
// answered in a struct that holds a view, as aws-smithy-runtime's extract_endpoint_auth_scheme_config.
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
enum Document {
    Null,
    Array(Vec<Document>),
    Object(HashMap<String, Document>),
    String(String),
}
impl Document {
    fn as_object(&self) -> Option<&HashMap<String, Document>> {
        if let Self::Object(o) = self { Some(o) } else { None }
    }
    fn as_string(&self) -> Option<&str> {
        if let Self::String(s) = self { Some(s) } else { None }
    }
}
struct Endpoint {
    properties: HashMap<String, Document>,
}
impl Endpoint {
    fn properties(&self) -> &HashMap<String, Document> {
        &self.properties
    }
}
struct Config<'a>(Option<&'a Document>);

fn extract<'a>(endpoint: &'a Endpoint, id: &str) -> Result<Config<'a>, String> {
    let schemes = match endpoint.properties().get("schemes") {
        Some(Document::Array(schemes)) => schemes,
        None => return Ok(Config(None)),
        _other => return Err("expected an array".into()),
    };
    let found = schemes
        .iter()
        .find(|doc| doc.as_object().and_then(|o| o.get("name")).and_then(Document::as_string) == Some(id))
        .ok_or("missing".to_string())?;
    Ok(Config(Some(found)))
}
// One arm for both that leave.
fn last_text(endpoint: &Endpoint) -> Option<&Document> {
    let schemes = match endpoint.properties().get("schemes") {
        Some(Document::Array(schemes)) => schemes,
        _ => return None,
    };
    schemes.iter().find(|d| d.as_string().is_some())
}

fn main() {
    let named = |n: &str| Document::Object(HashMap::from([("name".to_string(), Document::String(n.to_string()))]));
    let full = Endpoint {
        properties: HashMap::from([("schemes".to_string(), Document::Array(vec![Document::Null, named("sigv4"), Document::String("text".to_string())]))]),
    };
    let wrong = Endpoint { properties: HashMap::from([("schemes".to_string(), Document::Null)]) };
    let bare = Endpoint { properties: HashMap::new() };
    for e in [&full, &wrong, &bare] {
        for id in ["sigv4", "none"] {
            match extract(e, id) {
                Ok(c) => println!("{:?}", c.0),
                Err(e) => println!("err {e}"),
            }
        }
        println!("{:?}", last_text(e));
    }
}
