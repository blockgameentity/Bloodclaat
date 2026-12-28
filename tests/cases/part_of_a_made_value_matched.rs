//! `match` on what a getter lends of a value that a call makes, with a part of it that holds borrowed bytes cloned into the
//! answer, as `resolve_message` in protobuf.

#[derive(Debug, Clone)]
struct Message<'a> {
    raw: &'a [u8],
    names: Vec<String>,
}

#[derive(Debug, Clone)]
enum Runtime<'a> {
    Number(u32),
    Message(Message<'a>),
}

#[derive(Debug, Clone)]
struct Type<'a> {
    runtime: Runtime<'a>,
}

impl<'a> Type<'a> {
    fn runtime(&self) -> &Runtime<'a> {
        &self.runtime
    }
}

enum Forward<'a> {
    Known(Type<'a>),
    Named(&'a [u8]),
}

impl<'a> Forward<'a> {
    fn resolve(&self, prefix: &str) -> Type<'a> {
        match self {
            Forward::Known(t) => t.clone(),
            Forward::Named(raw) => Type { runtime: Runtime::Message(Message { raw, names: vec![format!("{prefix}.{}", raw.len())] }) },
        }
    }

    fn resolve_message(&self, prefix: &str) -> Message<'a> {
        match self.resolve(prefix).runtime() {
            Runtime::Message(m) => m.clone(),
            _ => panic!("not message"),
        }
    }

    fn names(&self, prefix: &str) -> Vec<String> {
        match self.resolve(prefix).runtime() {
            Runtime::Message(m) => m.names.clone(),
            Runtime::Number(n) => vec![n.to_string()],
        }
    }
}

fn main() {
    let bytes = vec![1u8, 2, 3];
    let named = Forward::Named(&bytes);
    println!("{:?}", named.resolve_message("pkg"));
    println!("{:?}", named.names("other"));
    let known = Forward::Known(Type { runtime: Runtime::Number(7) });
    println!("{:?}", known.names("pkg"));
    let message = Forward::Known(Type { runtime: Runtime::Message(Message { raw: &bytes[1..], names: vec!["two".to_string()] }) });
    println!("{:?}", message.resolve_message("pkg"));
}
