// Generic types that hold themselves, which Blood links only as one type per argument: built, walked,
// changed and dropped through inherent methods and free functions, at two arguments each.

enum Tree<T> {
    Leaf(T),
    Node(Vec<Tree<T>>),
}

impl<T: Clone> Tree<T> {
    fn leaves(&self, into: &mut Vec<T>) {
        match self {
            Tree::Leaf(value) => into.push(value.clone()),
            Tree::Node(kids) => {
                for kid in kids {
                    kid.leaves(into);
                }
            }
        }
    }

    fn add(&mut self, tree: Tree<T>) {
        match self {
            Tree::Leaf(_) => {}
            Tree::Node(kids) => kids.push(tree),
        }
    }
}

struct List<T> {
    value: T,
    next: Option<Box<List<T>>>,
}

impl<T: Clone> List<T> {
    fn new(value: T) -> Self {
        List { value, next: None }
    }

    fn push(self, value: T) -> List<T> {
        List { value, next: Some(Box::new(self)) }
    }

    fn values(&self) -> Vec<T> {
        let mut all = vec![self.value.clone()];
        let mut at = &self.next;
        while let Some(node) = at {
            all.push(node.value.clone());
            at = &node.next;
        }
        all
    }
}

fn depth<T>(tree: &Tree<T>) -> u32 {
    match tree {
        Tree::Leaf(_) => 1,
        Tree::Node(kids) => 1 + kids.iter().map(depth).max().unwrap_or(0),
    }
}

fn main() {
    let mut numbers: Tree<u32> = Tree::Node(vec![Tree::Leaf(3)]);
    numbers.add(Tree::Node(vec![Tree::Leaf(4), Tree::Leaf(5)]));
    let mut found = Vec::new();
    numbers.leaves(&mut found);
    println!("{found:?} {}", depth(&numbers));

    let words: Tree<String> = Tree::Node(vec![Tree::Leaf("a".to_string()), Tree::Leaf("b".to_string())]);
    let mut said = Vec::new();
    words.leaves(&mut said);
    println!("{} {}", said.join("+"), depth(&words));

    let list = List::new(1u64).push(2).push(3);
    println!("{:?}", list.values());
    let names = List::new("x".to_string()).push("y".to_string());
    println!("{:?}", names.values());
}
