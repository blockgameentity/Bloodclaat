//@ gap: a shared cell that holds a lent slice
// A list in a static lock whose items are pairs with a `&'static [u8]` in them: no slot holds a view.
use std::sync::RwLock;

static HOOKS: RwLock<Vec<(&'static [u8], String)>> = RwLock::new(Vec::new());

fn register(signature: &'static [u8], name: &str) {
    HOOKS.write().unwrap().push((signature, name.to_string()));
}

fn main() {
    register(&[1, 2], "one");
    for (signature, name) in HOOKS.read().unwrap().iter() {
        println!("{:?} {}", signature, name);
    }
}
