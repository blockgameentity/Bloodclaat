use std::cell::RefCell;

#[derive(Debug)]
struct Node(String);
impl Drop for Node {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

#[derive(Debug)]
enum Frame {
    Expr(Node),
    Literal(Vec<u8>),
    Alt,
}

struct Trans {
    stack: RefCell<Vec<Frame>>,
}

struct Walker<'a> {
    trans: &'a Trans,
}

impl<'a> Walker<'a> {
    fn trans(&self) -> &Trans {
        self.trans
    }

    fn push_char(&self, ch: char) {
        let mut buf = [0; 4];
        let bytes = ch.encode_utf8(&mut buf).as_bytes();
        let mut stack = self.trans().stack.borrow_mut();
        if let Some(Frame::Literal(literal)) = stack.last_mut() {
            literal.extend_from_slice(bytes);
        } else {
            stack.push(Frame::Literal(bytes.to_vec()));
        }
    }

    fn push_byte(&self, byte: u8) {
        let mut stack = self.trans().stack.borrow_mut();
        if let Some(Frame::Literal(literal)) = stack.last_mut() {
            literal.push(byte);
        } else {
            stack.push(Frame::Literal(vec![byte]));
        }
    }
}

fn main() {
    let trans = Trans { stack: RefCell::new(vec![Frame::Alt, Frame::Expr(Node("x".to_string()))]) };
    let walker = Walker { trans: &trans };
    walker.push_char('a');
    walker.push_char('é');
    walker.push_byte(7);
    println!("{:?}", trans.stack.borrow());
}
