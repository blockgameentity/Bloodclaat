// A decoder lends the frame it is at, to read or to write, and an iterator over it takes each one out, as gif's.
#[derive(Debug, Clone, Default)]
struct Frame { width: u16, data: Vec<u8> }
#[derive(Debug)]
struct Broken { why: String }
struct Decoder { current: Option<Frame>, left: Vec<u8> }
impl Decoder {
    fn current_frame_mut(&mut self) -> &mut Frame { self.current.as_mut().unwrap() }
    fn current_frame(&self) -> &Frame { self.current.as_ref().unwrap() }
    fn read_next_frame(&mut self) -> Result<Option<&Frame>, Broken> {
        match self.left.pop() {
            Some(0) => Err(Broken { why: "nought".to_string() }),
            Some(n) => {
                self.current = Some(Frame { width: n as u16, data: vec![n; 2] });
                self.current_frame_mut().width += 1;
                Ok(Some(self.current_frame()))
            }
            None => Ok(None),
        }
    }
    fn take_current_frame(&mut self) -> Option<Frame> { self.current.take() }
}
struct Frames { inner: Decoder, ended: bool }
impl Iterator for Frames {
    type Item = Result<Frame, Broken>;
    fn next(&mut self) -> Option<Self::Item> {
        if !self.ended {
            match self.inner.read_next_frame() {
                Ok(Some(_)) => self.inner.take_current_frame().map(Ok),
                Ok(None) => {
                    self.ended = true;
                    None
                }
                Err(err) => {
                    self.ended = true;
                    Some(Err(err))
                }
            }
        } else {
            None
        }
    }
}

fn main() {
    let mut frames = Frames { inner: Decoder { current: None, left: vec![0, 5, 4] }, ended: false };
    for _ in 0..4 { println!("{:?}", frames.next()); }
    let mut whole = Frames { inner: Decoder { current: None, left: vec![9] }, ended: false };
    if let Ok(Some(frame)) = whole.inner.read_next_frame() { println!("{} {}", frame.width, frame.data.len()); }
    println!("{}", whole.inner.current_frame_mut().width);
    println!("{:?}", whole.next().is_none());
}
