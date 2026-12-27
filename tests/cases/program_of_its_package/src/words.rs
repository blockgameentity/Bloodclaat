//! Both crates of the package have this module, each its own build of it.
#[derive(Debug, Default)]
pub struct Words(pub Vec<String>);

impl Words {
    pub fn of(text: &str) -> Words {
        Words(text.split(' ').map(str::to_string).collect())
    }
}
