fn main() {
    println!("{:?} {:?}", tiff::decode(&[256, 384]), tiff::decode(&[]));
    println!("{:.1?}", tiff::decode(&[512]));
}
