// A map keyed by `Cow<str>` is asked by a `&str`, whether the key it holds is borrowed or owned, and what
// `?` takes out of it is lent on in a struct.
use std::borrow::Cow;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
struct Row(Vec<u8>);
struct Kept<'a>(Option<&'a Row>);
fn kept<'a>(m: &'a HashMap<Cow<'static, str>, Row>, name: &str) -> Result<Kept<'a>, String> {
    let found = m.get(name).ok_or("missing".to_string())?;
    Ok(Kept(Some(found)))
}

fn main() {
    let mut m: HashMap<Cow<'static, str>, Row> = HashMap::new();
    m.insert("lent".into(), Row(vec![1]));
    m.insert(Cow::Owned("own".to_string()), Row(vec![2, 3]));
    for name in ["lent", "own", "none"] {
        println!("{name} {:?} {}", m.get(name), m.contains_key(name));
        match kept(&m, name) {
            Ok(k) => println!("{:?}", k.0),
            Err(e) => println!("{e}"),
        }
    }
    let mut keys: Vec<_> = m.keys().map(|k| (k.to_string(), matches!(k, Cow::Borrowed(_)))).collect();
    keys.sort();
    println!("{keys:?}");
    println!("{:?} {:?}", m.remove("own"), m.len());
}
