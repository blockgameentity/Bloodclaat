//! `bool::then_some` of a borrowed slice, as a store of the name before answers none where there
//! was none.

struct Names {
    previous: Vec<Vec<u8>>,
}

impl Names {
    fn previous(&self, directory: usize) -> Option<&[u8]> {
        let previous = &self.previous[directory];
        (!previous.is_empty()).then_some(previous)
    }
}

fn main() {
    let names = Names { previous: vec![b"a".to_vec(), Vec::new()] };
    for i in 0..2 {
        println!("{:?}", names.previous(i));
    }
}
