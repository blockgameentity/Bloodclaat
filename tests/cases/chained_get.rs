fn pick(data: &[u8], from: usize, size: usize) -> Result<&[u8], ()> {
    data.get(from..).ok_or(())?.get(..size).ok_or(())
}

fn tail(data: &[u8], from: usize) -> Option<&u8> {
    data.get(from..)?.last()
}

pub fn run() -> String {
    let data = [1u8, 2, 3, 4, 5];
    format!("{:?} {:?} {:?} {:?}", pick(&data, 1, 2), pick(&data, 9, 1), tail(&data, 2), tail(&data, 7))
}
