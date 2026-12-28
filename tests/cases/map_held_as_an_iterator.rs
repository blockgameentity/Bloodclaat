// `m.iter()` of a whole `HashMap` held as a value: a cursor over the entries. A trait's method for `HashMap<K, V>` of any
// `K` and `V` answers one, as does one for an enum of maps.
use std::collections::hash_map;
use std::collections::HashMap;
use std::fmt::Debug;
use std::hash::Hash;

struct Pairs<'a, K, V> {
    iter: hash_map::Iter<'a, K, V>,
}

trait Listed {
    fn listed(&self) -> Vec<String>;
}

impl<'a, K: Debug, V: Debug> Pairs<'a, K, V> {
    fn all(&mut self) -> Vec<String> {
        let mut out = Vec::new();
        while let Some((k, v)) = self.iter.next() {
            out.push(format!("{:?}={:?}", k, v));
        }
        out.sort();
        out
    }
}

fn pairs<K: Clone + Eq + Hash + Debug, V: Clone + Debug>(map: &HashMap<K, V>) -> Pairs<'_, K, V> {
    Pairs { iter: map.iter() }
}

impl<K: Clone + Eq + Hash + Debug, V: Clone + Debug> Listed for HashMap<K, V> {
    fn listed(&self) -> Vec<String> {
        pairs(self).all()
    }
}

enum Maps {
    Num(HashMap<u32, Vec<u8>>),
    Text(HashMap<String, String>),
}

enum MapsIter<'a> {
    Num(hash_map::Iter<'a, u32, Vec<u8>>),
    Text(hash_map::Iter<'a, String, String>),
}

impl Maps {
    fn walk(&self) -> MapsIter<'_> {
        match self {
            Maps::Num(m) => MapsIter::Num(m.iter()),
            Maps::Text(m) => MapsIter::Text(m.iter()),
        }
    }
}

impl<'a> MapsIter<'a> {
    fn count_of(&mut self) -> usize {
        let mut n = 0;
        match self {
            MapsIter::Num(i) => {
                while let Some((k, v)) = i.next() {
                    n += *k as usize + v.len();
                }
            }
            MapsIter::Text(i) => {
                while let Some((k, v)) = i.next() {
                    n += k.len() * 10 + v.len();
                }
            }
        }
        n
    }
}

fn main() {
    let mut nums = HashMap::new();
    nums.insert(3u32, vec![1u8, 2]);
    nums.insert(7, vec![]);
    let mut texts = HashMap::new();
    texts.insert("one".to_string(), "eins".to_string());
    texts.insert("two".to_string(), "zwei!".to_string());
    println!("{:?} {:?}", nums.listed(), texts.listed());
    let maps = [Maps::Num(nums), Maps::Text(texts), Maps::Num(HashMap::new())];
    for m in &maps {
        println!("{}", m.walk().count_of());
    }
}
