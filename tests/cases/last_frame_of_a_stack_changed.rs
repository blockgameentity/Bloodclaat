// The last frame of a stack, changed in what it holds and then for another variant.
#[derive(Debug)]
enum Frame { StartTagPending { name: String, attrs: String }, Open { name: String } }
struct Ser { output: String, frames: Vec<Frame>, root: Option<(String, Option<String>)> }
impl Ser {
    fn flush_start_tag(&mut self) {
        if let Some(frame) = self.frames.last_mut() {
            if let Frame::StartTagPending { name, attrs } = frame {
                self.output.push_str(attrs);
                self.output.push('>');
                let name = std::mem::take(name);
                *frame = Frame::Open { name };
            }
        }
    }
    fn open(&mut self, name: &str) {
        self.output.push('<');
        self.output.push_str(name);
        self.frames.push(Frame::StartTagPending { name: name.to_owned(), attrs: String::new() });
    }
    fn write_xmlns(&mut self, own: Option<&str>, inherited: Option<&(String, Option<String>)>) {
        use std::fmt::Write;
        let taken = if self.frames.len() == 1 && own.is_none() && inherited.is_none() { self.root.take() } else { None };
        let Some(Frame::StartTagPending { attrs, .. }) = self.frames.last_mut() else {
            return;
        };
        if let Some(uri) = own {
            write!(attrs, " xmlns=\"{}\"", uri).unwrap();
        } else if let Some((uri, prefix)) = inherited {
            match prefix.as_deref() {
                Some(p) => write!(attrs, " xmlns:{p}=\"{uri}\"").unwrap(),
                None => write!(attrs, " xmlns=\"{uri}\"").unwrap(),
            }
        } else if let Some((uri, prefix)) = taken {
            match prefix {
                Some(p) => write!(attrs, " xmlns:{p}=\"{uri}\"").unwrap(),
                None => write!(attrs, " xmlns=\"{uri}\"").unwrap(),
            }
        }
    }
    fn close(&mut self) {
        self.flush_start_tag();
        match self.frames.pop() {
            Some(Frame::Open { name }) => { self.output.push_str("</"); self.output.push_str(&name); self.output.push('>'); }
            other => println!("no open frame: {other:?}"),
        }
    }
}
fn main() {
    let plain: (String, Option<String>) = ("urn:b".into(), None);
    let named: (String, Option<String>) = ("urn:c".into(), Some("c".into()));
    let mut s = Ser { output: String::new(), frames: Vec::new(), root: Some(("urn:r".into(), Some("r".into()))) };
    s.write_xmlns(Some("nowhere"), None);
    s.flush_start_tag();
    s.open("a");
    s.write_xmlns(None, None);
    s.flush_start_tag();
    s.write_xmlns(Some("late"), None);
    s.flush_start_tag();
    s.open("b");
    s.write_xmlns(None, Some(&plain));
    s.write_xmlns(Some("own"), Some(&plain));
    println!("{:?}", s.frames);
    s.close();
    s.open("c");
    s.write_xmlns(None, Some(&named));
    s.close();
    println!("{:?}", s.frames);
    s.close();
    s.close();
    println!("{} {:?}", s.output, s.root);
}
