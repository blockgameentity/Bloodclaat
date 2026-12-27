use coder::Encoder;

pub fn run() -> String {
    let mut four = Encoder::<4>::new();
    let mut two = Encoder::<2>::new();
    let rounds = [four.encode(&[1, 2, 3, 4]), four.encode(&[5, 6]), two.encode(&[0, 27, 2, 9, 9, 9, 1])];
    format!("{rounds:?} {:?} {:?} {:?} {:?}", four.rows, two.rows, four.block, two.block)
}
