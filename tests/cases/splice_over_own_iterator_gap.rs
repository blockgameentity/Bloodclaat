//@ gap: a method written for a struct over a list's iterator, on one over an iterator of the program
// indexmap's set::Splice, a struct over its map's Splice whose items come from an iterator of the crate.
pub struct Units(std::vec::IntoIter<u32>);

impl Iterator for Units {
    type Item = (u32, ());
    fn next(&mut self) -> Option<(u32, ())> {
        self.0.next().map(|x| (x, ()))
    }
}

pub struct MapSplice<I: Iterator<Item = (K, V)>, K, V> {
    held: Vec<(K, V)>,
    with: I,
}

impl<I: Iterator<Item = (K, V)>, K, V> Iterator for MapSplice<I, K, V> {
    type Item = (K, V);
    fn next(&mut self) -> Option<(K, V)> {
        if let Some(x) = self.held.pop() {
            return Some(x);
        }
        self.with.next()
    }
}

impl<I: Iterator<Item = (K, V)> + ExactSizeIterator, K, V> ExactSizeIterator for MapSplice<I, K, V> {
    fn len(&self) -> usize {
        self.held.len() + self.with.len()
    }
}

impl ExactSizeIterator for Units {
    fn len(&self) -> usize {
        self.0.len()
    }
}

pub struct SetSplice {
    iter: MapSplice<Units, u32, ()>,
}

impl Iterator for SetSplice {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        Some(self.iter.next()?.0)
    }
}

impl ExactSizeIterator for SetSplice {
    fn len(&self) -> usize {
        self.iter.len()
    }
}

pub fn run() -> String {
    let mut map = MapSplice { held: vec![(1u32, 'a')], with: vec![(2u32, 'b')].into_iter() };
    let first = (map.next(), map.next(), map.next());
    let mut set = SetSplice { iter: MapSplice { held: vec![(7u32, ())], with: Units(vec![8u32].into_iter()) } };
    format!("{} {:?} {:?} {:?} {:?}", set.len(), first, set.next(), set.next(), set.next())
}
