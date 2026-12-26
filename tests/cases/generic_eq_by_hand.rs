//! A generic type writes its own `eq`, over a closure and a lookup, and a type that holds itself
//! through it is compared by it: the order of the pairs does not count.
struct Pairs<K, V> {
    items: Vec<(K, V)>,
}

impl<K: Eq, V> Pairs<K, V> {
    fn get(&self, key: &K) -> Option<&V> {
        self.items.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }
}

impl<K: Eq, V: PartialEq> PartialEq for Pairs<K, V> {
    fn eq(&self, other: &Self) -> bool {
        if self.items.len() != other.items.len() {
            return false;
        }
        self.items.iter().all(|(key, value)| other.get(key).map_or(false, |v| *value == *v))
    }
}

struct Named {
    pairs: Pairs<String, Tree>,
}

impl PartialEq for Named {
    fn eq(&self, other: &Self) -> bool {
        self.pairs.eq(&other.pairs)
    }
}

#[derive(PartialEq)]
enum Tree {
    Leaf(u8),
    List(Vec<Tree>),
    Node(Named),
}

fn node(items: Vec<(&str, Tree)>) -> Tree {
    Tree::Node(Named { pairs: Pairs { items: items.into_iter().map(|(k, v)| (k.to_string(), v)).collect() } })
}

fn main() {
    let one = node(vec![("a", Tree::Leaf(1)), ("b", node(vec![("x", Tree::Leaf(2)), ("y", Tree::Leaf(3))]))]);
    let turned = node(vec![("b", node(vec![("y", Tree::Leaf(3)), ("x", Tree::Leaf(2))])), ("a", Tree::Leaf(1))]);
    let other = node(vec![("b", node(vec![("y", Tree::Leaf(3)), ("x", Tree::Leaf(4))])), ("a", Tree::Leaf(1))]);
    println!("{} {}", one == turned, one != turned);
    println!("{} {}", one == other, one != other);
    let lists = [Tree::List(vec![Tree::Leaf(1), one]), Tree::List(vec![Tree::Leaf(1), turned]), Tree::List(vec![other, Tree::Leaf(1)])];
    println!("{} {}", lists[0] == lists[1], lists[0] == lists[2]);
}
