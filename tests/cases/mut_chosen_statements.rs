// A `&mut` chosen by match arms of which one does something before it answers.
fn noted() {
    println!("first");
}

fn main() {
    let mut first = String::from("a");
    for pick in [true, false] {
        let mut b;
        let buf: &mut String = match pick {
            true => {
                noted();
                &mut first
            }
            _ => {
                b = String::new();
                &mut b
            }
        };
        buf.push('x');
        println!("{}", buf);
    }
    println!("[{first}]");
}
