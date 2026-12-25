//! An `Arc` of a struct with `OnceLock` fields set after it is shared, kept in maps.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

struct Shader {
    stage: &'static str,
    hash: OnceLock<String>,
    container: Cow<'static, [u8]>,
    inputs: OnceLock<Arc<[(u32, u8)]>>,
    twin: Option<(String, u8)>,
}

impl Shader {
    fn source_hash(&self) -> &str {
        self.hash.get_or_init(|| format!("h{}", self.container.len()))
    }
}

static SHADERS: Mutex<Option<HashMap<u64, Arc<Shader>>>> = Mutex::new(None);

fn shader(stage: &'static str, bytes: &[u8]) -> Arc<Shader> {
    let mut shaders = SHADERS.lock().unwrap();
    shaders
        .get_or_insert_with(Default::default)
        .entry(bytes.len() as u64)
        .or_insert_with(|| {
            Arc::new(Shader { stage, hash: OnceLock::new(), container: Cow::Owned(bytes.to_vec()), inputs: OnceLock::new(), twin: None })
        })
        .clone()
}

fn twin_of(source: &Arc<Shader>, pixels: u8) -> Arc<Shader> {
    static TWINS: Mutex<Option<HashMap<(String, u8), Arc<Shader>>>> = Mutex::new(None);
    let plain = source.source_hash().to_owned();
    TWINS
        .lock()
        .unwrap()
        .get_or_insert_with(HashMap::new)
        .entry((plain.clone(), pixels))
        .or_insert_with(|| {
            Arc::new(Shader { stage: source.stage, hash: OnceLock::new(), container: source.container.clone(), inputs: OnceLock::new(), twin: Some((plain, pixels)) })
        })
        .clone()
}

fn cached(hash: &str) -> Option<Arc<Shader>> {
    static SEEN: Mutex<Option<HashMap<String, Arc<Shader>>>> = Mutex::new(None);
    if let Some(found) = SEEN.lock().unwrap().as_ref().and_then(|m| m.get(hash)).cloned() {
        return Some(found);
    }
    let made = shader("pixel", hash.as_bytes());
    SEEN.lock().unwrap().get_or_insert_with(HashMap::new).insert(hash.to_owned(), made.clone());
    Some(made)
}

fn main() {
    let a = shader("vertex", &[1, 2, 3]);
    let b = shader("vertex", &[1, 2, 3]);
    let _ = a.inputs.set(Arc::from(vec![(1u32, 2u8)]));
    println!("{} {} {}", b.stage, b.source_hash(), b.inputs.get().map_or(0, |i| i.len()));
    let t = twin_of(&a, 7);
    println!("{} {:?} {}", t.source_hash(), t.twin, Arc::ptr_eq(&a, &b));
    let c = cached("abcd").unwrap();
    let d = cached("abcd").unwrap();
    println!("{} {}", c.source_hash(), Arc::ptr_eq(&c, &d));
}
