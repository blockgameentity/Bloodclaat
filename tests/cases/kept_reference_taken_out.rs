//! `take` and `replace` of a value that keeps a reference.
#[derive(Debug, PartialEq)]
pub struct Document {
    names: Vec<String>,
    next: Vec<Option<usize>>,
}

#[derive(Clone, Copy)]
pub struct Node<'a> {
    id: usize,
    doc: &'a Document,
}

impl<'a> PartialEq for Node<'a> {
    fn eq(&self, other: &Node<'a>) -> bool {
        self.id == other.id
    }
}

impl<'a> Node<'a> {
    fn sibling(&self) -> Option<Node<'a>> {
        self.doc.next[self.id].map(|id| Node { id, doc: self.doc })
    }
}

pub struct Children<'a> {
    front: Option<Node<'a>>,
    back: Option<Node<'a>>,
}

impl<'a> Iterator for Children<'a> {
    type Item = Node<'a>;
    fn next(&mut self) -> Option<Node<'a>> {
        if self.front == self.back {
            let node = self.front.take();
            self.back = None;
            node
        } else {
            let node = self.front.take();
            self.front = node.as_ref().and_then(|n| n.sibling());
            node
        }
    }
}

pub fn run() -> String {
    let doc = Document { names: vec!["a".into(), "b".into(), "c".into()], next: vec![Some(1), Some(2), None] };
    let all = Children { front: Some(Node { id: 0, doc: &doc }), back: Some(Node { id: 2, doc: &doc }) };
    let mut names = Vec::new();
    for n in all {
        names.push(n.doc.names[n.id].clone());
    }
    let mut place = Some(Node { id: 1, doc: &doc });
    let old = std::mem::replace(&mut place, Some(Node { id: 2, doc: &doc }));
    let left = place.take().map(|n| n.id);
    format!("{:?} {:?} {:?} {}", names, old.map(|n| n.id), left, place.is_none())
}
